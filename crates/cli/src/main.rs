use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const HELLO_LIB: &str = include_str!("../../../examples/hello-world/src/lib.rs");
const HELLO_HTML: &str = include_str!("../../../examples/hello-world/index.html");
const HELLO_JS: &str = include_str!("../../../examples/hello-world/app.js");
const HELLO_FASTUI: &str = include_str!("../../../examples/hello-world/app.fastui");
const HELLO_TEMPLATE_CARGO: &str = r#"[package]
name = "fastui-app"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
publish = false

[lib]
crate-type = ["cdylib"]

[workspace]
"#;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn command_emit_html(path: Option<&str>) -> Result<(), String> {
    let path =
        path.ok_or_else(|| "missing markup file. Usage: fastui emit-html <file>".to_owned())?;
    let source =
        fs::read_to_string(path).map_err(|error| format!("could not read {path}: {error}"))?;
    let template =
        fastui_compiler::parse(&source).map_err(|diagnostic| format!("{path}: {diagnostic}"))?;
    let analysis = fastui_compiler::analyze_template(&template);
    if let Some(diagnostic) = analysis.unsupported_constructs.first() {
        return Err(format!("{path}: {diagnostic}"));
    }
    let optimized = fastui_compiler::optimize_template(&template);
    print!("{}", fastui_compiler::render_static_html(&optimized));
    Ok(())
}

fn command_inspect(path: Option<&str>) -> Result<(), String> {
    let path =
        path.ok_or_else(|| "missing markup file. Usage: fastui inspect <file>".to_owned())?;
    let source =
        fs::read_to_string(path).map_err(|error| format!("could not read {path}: {error}"))?;
    let template =
        fastui_compiler::parse(&source).map_err(|diagnostic| format!("{path}: {diagnostic}"))?;
    #[cfg(debug_assertions)]
    {
        let instructions = fastui_compiler::generate_dom_instructions(&template);
        for warning in fastui_compiler::development_warnings(&template) {
            println!(
                "warning: {} at line {}, column {}",
                warning.message, warning.span.line, warning.span.column
            );
        }
        for binding in fastui_compiler::inspect_dom_instructions(&instructions) {
            println!("{binding}");
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = template;
        println!("DOM inspection is available only in development builds.");
    }
    Ok(())
}

fn command_size(directory: Option<&str>) -> Result<(), String> {
    let root = project_root(directory)?;
    build_project(&root)?;
    let dist = root.join("dist");
    println!("FastUI release artifact report");
    for name in ["index.html", "app.js", "app.wasm"] {
        let path = dist.join(name);
        if path.is_file() {
            let bytes = fs::read(&path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))?;
            println!("{name}: raw={} bytes", bytes.len());
        }
    }
    println!("Compression: run `node scripts/size-report.js examples/hello-world/dist`");
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("new") => command_new(args.get(1).map(String::as_str)),
        Some("build") => command_build(args.get(1).map(String::as_str)),
        Some("dev") => command_dev(args.get(1).map(String::as_str)),
        Some("check") => command_check(),
        Some("parse") => command_parse(args.get(1).map(String::as_str)),
        Some("emit-html") => command_emit_html(args.get(1).map(String::as_str)),
        Some("size") => command_size(args.get(1).map(String::as_str)),
        Some("inspect") => command_inspect(args.get(1).map(String::as_str)),
        Some("help" | "--help" | "-h") => {
            print_help();
            Ok(())
        }
        Some(command) => Err(format!(
            "unknown command '{command}'. Run `fastui help` for usage."
        )),
        None => {
            print_help();
            Ok(())
        }
    }
}

fn print_help() {
    println!(
        "FastUI CLI\n\n\
         Usage:\n\
         \x20 fastui new <name>       Create a hello-world project\n\
         \x20 fastui build [dir]      Build a project to dist/\n\
         \x20 fastui dev [dir]        Build and serve dist/ locally\n\
         \x20 fastui check            Check formatting and tests\n\
         \x20 fastui parse <file>     Parse a FastUI markup file\n\
         \x20 fastui emit-html <file> Render static HTML for a FastUI markup file\n\
         \x20 fastui size [dir]      Report raw, gzip, and Brotli-like shell sizes\n\
         \x20 fastui inspect <file> Inspect development DOM bindings\n\
         \x20 fastui help             Show this help\n"
    );
}

fn command_new(name: Option<&str>) -> Result<(), String> {
    let name = name.ok_or_else(|| "missing project name. Usage: fastui new <name>".to_owned())?;
    if name.trim().is_empty() || name.contains(['/', '\\']) {
        return Err("project name must be a single directory name".to_owned());
    }

    let root = env::current_dir()
        .map_err(|error| error.to_string())?
        .join(name);
    if root.exists() {
        return Err(format!("{} already exists", root.display()));
    }

    fs::create_dir_all(root.join("src"))
        .map_err(|error| format!("could not create project: {error}"))?;

    let mut manifest = HELLO_TEMPLATE_CARGO.to_owned();
    manifest = manifest.replace("fastui-app", &crate_name(name));
    fs::write(root.join("Cargo.toml"), manifest)
        .map_err(|error| format!("could not write Cargo.toml: {error}"))?;
    fs::write(root.join("src/lib.rs"), HELLO_LIB)
        .map_err(|error| format!("could not write src/lib.rs: {error}"))?;
    fs::write(root.join("index.html"), HELLO_HTML)
        .map_err(|error| format!("could not write index.html: {error}"))?;
    fs::write(root.join("app.js"), HELLO_JS)
        .map_err(|error| format!("could not write app.js: {error}"))?;
    fs::write(root.join("app.fastui"), HELLO_FASTUI)
        .map_err(|error| format!("could not write app.fastui: {error}"))?;

    println!("Created {name}");
    println!("Next:");
    println!("  cargo run -p fastui-cli -- build {name}");
    println!("  cargo run -p fastui-cli -- dev {name}");
    Ok(())
}

fn crate_name(name: &str) -> String {
    let mut result = String::new();
    for (index, character) in name.chars().enumerate() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_lowercase());
        } else if index > 0 {
            result.push('-');
        }
    }
    let result = result.trim_matches('-');
    if result.is_empty() {
        "fastui-app".to_owned()
    } else {
        result.to_owned()
    }
}

fn command_build(directory: Option<&str>) -> Result<(), String> {
    let root = project_root(directory)?;
    build_project(&root)?;
    println!("Built {}", root.join("dist").display());
    Ok(())
}

fn command_dev(directory: Option<&str>) -> Result<(), String> {
    let root = project_root(directory)?;
    build_project(&root)?;

    let dist = root.join("dist");
    let listener = TcpListener::bind(("127.0.0.1", 4173))
        .map_err(|error| format!("could not listen on http://127.0.0.1:4173: {error}"))?;
    println!("FastUI dev server: http://127.0.0.1:4173");
    println!("Static files: {}", dist.display());

    for stream in listener.incoming().flatten() {
        if let Err(error) = serve_connection(stream, &dist) {
            eprintln!("could not serve request: {error}");
        }
    }
    Ok(())
}

fn project_root(directory: Option<&str>) -> Result<PathBuf, String> {
    let root = match directory {
        Some(directory) => env::current_dir()
            .map_err(|error| error.to_string())?
            .join(directory),
        None => env::current_dir().map_err(|error| error.to_string())?,
    };
    if !root.join("Cargo.toml").is_file() {
        return Err(format!("no Cargo.toml found in {}", root.display()));
    }
    Ok(root)
}

fn build_project(root: &Path) -> Result<(), String> {
    let status = cargo(&[
        "build",
        "--manifest-path",
        root.join("Cargo.toml")
            .to_str()
            .ok_or("invalid project path")?,
        "--target",
        "wasm32-unknown-unknown",
        "--release",
    ])?;
    require_success(status, "Cargo WASM build failed")?;

    let package = read_package_name(&root.join("Cargo.toml"))?;
    let package = package.replace('-', "_");
    let mut source = None;
    let mut searched = Vec::new();
    let mut search_root = Some(root);
    while let Some(directory) = search_root {
        let release_dir = directory.join("target/wasm32-unknown-unknown/release");
        searched.push(release_dir.display().to_string());
        for candidate in [
            release_dir.join(format!("{package}.wasm")),
            release_dir.join(format!("{package}_bg.wasm")),
        ] {
            if candidate.is_file() {
                source = Some(candidate);
                break;
            }
        }
        if source.is_some() {
            break;
        }
        search_root = directory.parent();
    }

    let source = source.ok_or_else(|| {
        format!(
            "expected WASM artifact for '{package}' not found. Searched: {}",
            searched.join(", ")
        )
    })?;

    if !source.is_file() {
        return Err(format!(
            "expected WASM artifact not found: {}",
            source.display()
        ));
    }

    let dist = root.join("dist");
    fs::create_dir_all(&dist).map_err(|error| format!("could not create dist/: {error}"))?;
    fs::copy(&source, dist.join("app.wasm"))
        .map_err(|error| format!("could not copy WASM artifact: {error}"))?;
    let index = root.join("index.html");
    if index.is_file() {
        let mut index_html = fs::read_to_string(&index)
            .map_err(|error| format!("could not read index.html: {error}"))?;
        let markup = root.join("app.fastui");
        if markup.is_file() {
            let source = fs::read_to_string(&markup)
                .map_err(|error| format!("could not read app.fastui: {error}"))?;
            let template = fastui_compiler::parse(&source)
                .map_err(|diagnostic| format!("app.fastui: {diagnostic}"))?;
            let analysis = fastui_compiler::analyze_template(&template);
            if let Some(diagnostic) = analysis.unsupported_constructs.first() {
                return Err(format!("app.fastui: {diagnostic}"));
            }
            let optimized = fastui_compiler::optimize_template(&template);
            let static_html = fastui_compiler::render_static_html(&optimized);
            if index_html.contains("<!--fastui-static-->") {
                index_html = index_html.replacen("<!--fastui-static-->", &static_html, 1);
            } else {
                return Err(
                    "index.html must contain <!--fastui-static--> for app.fastui output".to_owned(),
                );
            }
        }
        fs::write(dist.join("index.html"), index_html)
            .map_err(|error| format!("could not write dist/index.html: {error}"))?;
    }
    fs::copy(root.join("app.js"), dist.join("app.js"))
        .map_err(|error| format!("could not copy app.js: {error}"))?;
    generate_pwa_artifacts(root, &dist)?;
    Ok(())
}

fn generate_pwa_artifacts(root: &Path, dist: &Path) -> Result<(), String> {
    let config_path = root.join("fastui-pwa.json");
    if !config_path.is_file() {
        for name in [
            "manifest.webmanifest",
            "asset-manifest.json",
            "sw.js",
            "pwa.js",
        ] {
            let path = dist.join(name);
            if path.exists() {
                fs::remove_file(path).map_err(|error| {
                    format!("could not remove stale PWA artifact {name}: {error}")
                })?;
            }
        }
        return Ok(());
    }
    let source = fs::read_to_string(&config_path)
        .map_err(|error| format!("could not read fastui-pwa.json: {error}"))?;
    let config = fastui_pwa::PwaConfig::from_json(&source)
        .map_err(|error| format!("invalid fastui-pwa.json: {error}"))?;

    let manifest = config
        .manifest_json()
        .map_err(|error| format!("could not generate manifest: {error}"))?;
    fs::write(dist.join("manifest.webmanifest"), manifest)
        .map_err(|error| format!("could not write manifest.webmanifest: {error}"))?;

    let mut assets = Vec::new();
    assets.push("/".to_owned());
    for name in ["index.html", "app.js", "app.wasm"] {
        let path = dist.join(name);
        if path.is_file() {
            assets.push(format!("/{name}"));
        }
    }
    let asset_json = fastui_pwa::asset_manifest_json(&assets)
        .map_err(|error| format!("could not generate asset manifest: {error}"))?;
    fs::write(dist.join("asset-manifest.json"), asset_json)
        .map_err(|error| format!("could not write asset-manifest.json: {error}"))?;

    let mut hash = 0_u64;
    for asset in &assets {
        let file_name = asset.trim_start_matches('/');
        if let Ok(bytes) = fs::read(dist.join(file_name)) {
            for byte in bytes {
                hash = hash
                    .wrapping_mul(1099511628211)
                    .wrapping_add(u64::from(byte));
            }
        }
    }
    let cache_name = format!("fastui-v{hash:016x}");
    let worker = fastui_pwa::service_worker_js(&cache_name, &assets, &config.offline_fallback);
    fs::write(dist.join("sw.js"), worker)
        .map_err(|error| format!("could not write sw.js: {error}"))?;

    let registration = r#"window.addEventListener("load", () => {
  if (!("serviceWorker" in navigator)) return;
  const isLocalhost = location.hostname === "localhost" || location.hostname === "127.0.0.1";
  if (!window.isSecureContext && location.protocol !== "https:" && !isLocalhost) return;
  const hadController = Boolean(navigator.serviceWorker.controller);
  let refreshing = false;
  navigator.serviceWorker.addEventListener("controllerchange", () => {
    if (!hadController || refreshing) return;
    refreshing = true;
    window.location.reload();
  });
  navigator.serviceWorker.register("/sw.js")
    .then(() => navigator.serviceWorker.ready)
    .catch(error => {
      console.error("FastUI Service Worker registration failed:", error);
    });
});
"#;
    fs::write(dist.join("pwa.js"), registration)
        .map_err(|error| format!("could not write pwa.js: {error}"))?;

    let index_path = dist.join("index.html");
    let mut index = fs::read_to_string(&index_path)
        .map_err(|error| format!("could not read dist/index.html: {error}"))?;
    if !index.contains("manifest.webmanifest") {
        let link = "    <link rel=\"manifest\" href=\"/manifest.webmanifest\">\n";
        if let Some(position) = index.find("</head>") {
            index.insert_str(position, link);
        }
    }
    if !index.contains("pwa.js") {
        let script = "    <script src=\"/pwa.js\" defer></script>\n";
        if let Some(position) = index.find("</body>") {
            index.insert_str(position, script);
        }
    }
    fs::write(index_path, index)
        .map_err(|error| format!("could not update dist/index.html: {error}"))?;
    Ok(())
}

fn read_package_name(manifest: &Path) -> Result<String, String> {
    let text = fs::read_to_string(manifest)
        .map_err(|error| format!("could not read {}: {error}", manifest.display()))?;
    text.lines()
        .find_map(|line| {
            let line = line.trim();
            line.strip_prefix("name")
                .and_then(|rest| rest.trim_start().strip_prefix('='))
                .map(str::trim)
                .and_then(|name| name.strip_prefix('"'))
                .and_then(|name| name.strip_suffix('"'))
                .map(str::to_owned)
        })
        .ok_or_else(|| format!("could not find package name in {}", manifest.display()))
}

fn cargo(arguments: &[&str]) -> Result<ExitStatus, String> {
    Command::new("cargo")
        .args(arguments)
        .status()
        .map_err(|error| format!("could not execute Cargo: {error}"))
}

fn require_success(status: ExitStatus, message: &str) -> Result<(), String> {
    if status.success() {
        Ok(())
    } else {
        Err(message.to_owned())
    }
}

fn command_check() -> Result<(), String> {
    let status = cargo(&["fmt", "--all", "--", "--check"])?;
    require_success(status, "cargo fmt --check failed")?;
    let status = cargo(&["test", "--workspace"])?;
    require_success(status, "cargo test --workspace failed")?;
    let mut checked = 0;
    check_fastui_files(
        &env::current_dir().map_err(|error| error.to_string())?,
        &mut checked,
    )?;
    println!("Parsed {checked} FastUI markup files");
    Ok(())
}

fn command_parse(path: Option<&str>) -> Result<(), String> {
    let path = path.ok_or_else(|| "missing markup file. Usage: fastui parse <file>".to_owned())?;
    let source =
        fs::read_to_string(path).map_err(|error| format!("could not read {path}: {error}"))?;
    match fastui_compiler::parse(&source) {
        Ok(template) => {
            println!("Parsed {} root node(s) from {path}", template.nodes.len());
            Ok(())
        }
        Err(diagnostic) => Err(format!("{path}: {diagnostic}")),
    }
}

fn check_fastui_files(directory: &Path, checked: &mut usize) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("could not read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            if matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some(".git" | "target")
            ) {
                continue;
            }
            check_fastui_files(&path, checked)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "fastui")
        {
            let source = fs::read_to_string(&path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))?;
            fastui_compiler::parse(&source)
                .map_err(|diagnostic| format!("{}: {diagnostic}", path.display()))?;
            *checked += 1;
        }
    }
    Ok(())
}

fn serve_connection(mut stream: TcpStream, dist: &Path) -> Result<(), String> {
    let mut request = [0_u8; 2048];
    let count = stream
        .read(&mut request)
        .map_err(|error| format!("could not read request: {error}"))?;
    let request_line = String::from_utf8_lossy(&request[..count]);
    let raw_path = request_line
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or(raw_path);

    let relative = match path {
        "/" | "/index.html" => Some("index.html"),
        "/app.js" => Some("app.js"),
        "/app.wasm" => Some("app.wasm"),
        "/manifest.webmanifest" => Some("manifest.webmanifest"),
        "/asset-manifest.json" => Some("asset-manifest.json"),
        "/sw.js" => Some("sw.js"),
        "/pwa.js" => Some("pwa.js"),
        _ if is_missing_asset_path(path) => None,
        _ => Some("index.html"),
    };
    let Some(relative) = relative else {
        return write_not_found(&mut stream);
    };
    let file_path = dist.join(relative);
    if !file_path.is_file() {
        return write_not_found(&mut stream);
    }
    let file =
        fs::read(&file_path).map_err(|error| format!("could not read {}: {error}", relative))?;
    let content_type = match relative {
        "app.js" => "application/javascript",
        "app.wasm" => "application/wasm",
        "sw.js" | "pwa.js" => "application/javascript",
        "manifest.webmanifest" => "application/manifest+json",
        "asset-manifest.json" => "application/json",
        _ => "text/html; charset=utf-8",
    };
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
        file.len()
    );
    stream
        .write_all(headers.as_bytes())
        .and_then(|_| stream.write_all(&file))
        .map_err(|error| format!("could not write response: {error}"))
}

fn is_missing_asset_path(path: &str) -> bool {
    if path.starts_with("/api/") {
        return true;
    }
    let last_segment = path.rsplit('/').next().unwrap_or("");
    last_segment.contains('.')
}

fn write_not_found(stream: &mut TcpStream) -> Result<(), String> {
    let body = b"Not Found";
    let headers = format!(
        "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    );
    stream
        .write_all(headers.as_bytes())
        .and_then(|_| stream.write_all(body))
        .map_err(|error| format!("could not write 404 response: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn request(dist: &Path, path: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        let (server, _) = listener.accept().unwrap();
        write!(client, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        serve_connection(server, dist).unwrap();

        let mut response = Vec::new();
        client.read_to_end(&mut response).unwrap();
        String::from_utf8(response).unwrap()
    }

    fn temporary_dist() -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "fastui-cli-http-{}-{timestamp}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("index.html"), "<main>shell</main>").unwrap();
        fs::write(path.join("app.js"), "const app = true;").unwrap();
        path
    }

    #[test]
    fn crate_name_normalizes_project_names() {
        assert_eq!(crate_name("Hello World"), "hello-world");
        assert_eq!(crate_name("123"), "123");
        assert_eq!(crate_name("!!!"), "fastui-app");
    }

    #[test]
    fn project_root_requires_manifest() {
        let result = project_root(Some("does-not-exist"));
        assert!(result.is_err());
    }

    #[test]
    fn missing_asset_paths_are_distinguished_from_spa_routes() {
        assert!(is_missing_asset_path("/missing.wasm"));
        assert!(is_missing_asset_path("/api/users"));
        assert!(!is_missing_asset_path("/about"));
        assert!(!is_missing_asset_path("/users/alice"));
    }

    #[test]
    fn dev_server_strips_query_strings_and_returns_404_for_missing_assets() {
        let dist = temporary_dist();

        let queried_asset = request(&dist, "/app.js?v=1");
        assert!(queried_asset.starts_with("HTTP/1.1 200 OK"));
        assert!(queried_asset.ends_with("const app = true;"));

        let missing_asset = request(&dist, "/missing.css?v=1");
        assert!(missing_asset.starts_with("HTTP/1.1 404 Not Found"));

        let spa_route = request(&dist, "/users/alice?tab=profile");
        assert!(spa_route.starts_with("HTTP/1.1 200 OK"));
        assert!(spa_route.ends_with("<main>shell</main>"));

        fs::remove_dir_all(dist).unwrap();
    }

    #[test]
    fn pwa_template_is_valid_when_explicitly_enabled() {
        let config = fastui_pwa::PwaConfig::from_json(
            r#"{"name":"FastUI App","offline_fallback":"/index.html"}"#,
        )
        .unwrap();
        assert_eq!(config.name, "FastUI App");
        assert_eq!(config.offline_fallback, "/index.html");
    }
}

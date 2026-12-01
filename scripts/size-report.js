import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const directory = process.argv[2];
if (!directory) {
  console.error("Usage: node scripts/size-report.js <dist-directory>");
  process.exit(1);
}

for (const name of ["index.html", "app.js", "app.wasm"]) {
  const file = path.join(directory, name);
  if (!fs.existsSync(file)) {
    continue;
  }
  const bytes = fs.readFileSync(file);
  const gzip = zlib.gzipSync(bytes, { level: 9 }).length;
  const brotli = zlib.brotliCompressSync(bytes, {
    params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
  }).length;
  console.log(
    `${name}: raw=${bytes.length} gzip=${gzip} brotli=${brotli} bytes`,
  );
}

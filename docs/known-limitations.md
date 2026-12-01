# Known Limitations

## Implementation

- The `.fastui` parser does not validate Rust expressions.
- Static HTML does not evaluate dynamic expressions or activate components.
- DOM instruction generation is not a complete code generator.
- Browser DOM helpers are thin bindings, not an end-to-end generated application runtime.
- Text lists use full replacement and do not guarantee keyed identity.
- Full SSR/hydration is deferred.

## Verification

- Browser automation/Playwright is not installed.
- Edge and Chrome executables are present, but browser journeys are not automated.
- Firefox and Safari are not available/probed.
- Worker, PWA and router browser behavior lacks real-browser test evidence.
- Accessibility testing is incomplete.
- No stable hardware timing baseline exists.
- Firefox/Safari, Worker/router PWA lifecycle journeys, and framework comparisons are not
  browser-tested.

## Performance

No performance superiority is claimed. The only measured payload values are the hello-world
release artifact sizes, and they are not framework/runtime application payloads.

## Optional modules

Browser, router, Worker and PWA support are separate crates/artifacts. They must remain opt-in and
must not be linked by applications that do not use them.

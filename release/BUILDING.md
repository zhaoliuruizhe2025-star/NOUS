# Build NOUS 1.0.0

Use the [installation guides](../README.md#download-nous-100) to install a published release. The commands below are for building from the locked source; Core runs without the optional model.

## Windows x64

Use an x64 Windows host, Node.js, Rust with the x86_64-pc-windows-msvc target, Visual Studio C++ Build Tools, and WebView2. Run these commands from the source root.

~~~powershell
npm.cmd ci
npm.cmd run tauri -- build --ci --no-sign --bundles nsis --config src-tauri/tauri.v1-release.conf.json -- --locked
~~~

Find the installer in the Cargo release output under bundle/nsis.

## Apple silicon

Use an Apple silicon Mac with Xcode command-line tools, native ARM64 Node.js and Rust with the aarch64-apple-darwin target. Run from the source root.

~~~sh
bash release/build-macos-arm64.sh
~~~

## Release source

The release configuration sets the packaged version to 1.0.0. The npm and Cargo package version strings in the locked source predate that release override. Use the included .gitattributes to preserve checkout bytes, especially the SQL migration files. See [third-party notices](../THIRD_PARTY.md).

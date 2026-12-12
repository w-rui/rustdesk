# Domune workbench integration

Based on RustDesk 1.5.5 (`c8fcee54fa301850cbe22190e0c2dc38ba4f67bf`). Keep the upstream submodule revision. Build the Flutter client with the additional Cargo feature `domune` (`DOMUNE_RUSTDESK=1` for build.py). The Android Rust build must also enable this feature. Use a separate installation directory with trusted permissions and keep the native libraries beside the launcher.

The desktop host runs with `--domune-direct`. It accepts loopback connections on 21118, reports readiness on stdout, and exits on control pipe closure. The Node owns service publication and access revocation. RustDesk still authenticates the remote user. Configure a RustDesk login on the host before unattended use.

For desktop connections, Domune invokes the dedicated build with `--connect` and its local channel address. With `--domune-stdin`, an inherited anonymous pipe supplies one UTF-8 credential of up to 4096 bytes followed by EOF. Never pass passwords in arguments or URLs. Android requires a matching signing certificate and a single-use Binder callback. Local credentials expire after 15 seconds in the receiver. The client requests privacy mode where supported. Verify the target display separately.

Run isolated receiver tests with `rustc --edition 2021 --test src/domune.rs -o target/domune-test` after creating the target directory. Full client verification also requires the upstream Flutter and native toolchains.

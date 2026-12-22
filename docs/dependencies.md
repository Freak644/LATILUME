# v1.0.0 dependency inventory

Regenerate with python3 scripts/licenses.py after fetching locked crates. Includes build tools and optional platforms. Review unresolved entries before the major gate.

Ubuntu runtime packages use their distribution copyright files under /usr/share/doc. Zenity uses GPL-2.0-or-later, Python uses PSF terms and Paramiko uses LGPL terms. GTK and WebKitGTK carry LGPL and component licenses. Android uses platform APIs, the Android Gradle plugin and Kotlin build tooling. JUnit 4.13.2 is an EPL-1.0 test dependency. Test servers are fixture-only.

| Source | Package | Declared license or file |
|---|---|---|
| Cargo | adler2-2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| Cargo | aead-0.6.1 | MIT OR Apache-2.0 |
| Cargo | aes-0.9.4 | MIT OR Apache-2.0 |
| Cargo | aes-gcm-0.11.1 | Apache-2.0 OR MIT |
| Cargo | aho-corasick-1.1.5 | Unlicense OR MIT |
| Cargo | alloc-no-stdlib-3.0.0 | BSD-3-Clause |
| Cargo | alloc-stdlib-0.3.0 | BSD-3-Clause |
| Cargo | anyhow-1.0.105 | MIT OR Apache-2.0 |
| Cargo | arrayvec-0.7.9 | MIT OR Apache-2.0 |
| Cargo | async-channel-2.5.0 | Apache-2.0 OR MIT |
| Cargo | atk-0.19.0 | MIT |
| Cargo | atk-sys-0.19.0 | MIT |
| Cargo | atomic-waker-1.1.2 | Apache-2.0 OR MIT |
| Cargo | autocfg-1.5.2 | Apache-2.0 OR MIT |
| Cargo | base16ct-1.0.0 | Apache-2.0 OR MIT |
| Cargo | base64-0.21.7 | MIT OR Apache-2.0 |
| Cargo | base64-0.23.1 | MIT OR Apache-2.0 |
| Cargo | base64ct-1.8.3 | Apache-2.0 OR MIT |
| Cargo | bit-set-0.11.1 | Apache-2.0 OR MIT |
| Cargo | bit-vec-0.10.2 | Apache-2.0 OR MIT |
| Cargo | bitflags-2.13.2 | MIT OR Apache-2.0 |
| Cargo | blake2-0.11.0 | MIT OR Apache-2.0 |
| Cargo | blake3-1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| Cargo | block-buffer-0.12.2 | MIT OR Apache-2.0 |
| Cargo | block-buffer-0.12.3 | MIT OR Apache-2.0 |
| Cargo | block2-0.6.2 | MIT |
| Cargo | brotli-9.1.5 | BSD-3-Clause AND MIT |
| Cargo | brotli-decompressor-6.4.2 | BSD-3-Clause/MIT |
| Cargo | bumpalo-3.20.4 | MIT OR Apache-2.0 |
| Cargo | byteorder-1.5.1 | Unlicense OR MIT |
| Cargo | bytes-1.12.2 | MIT |
| Cargo | cairo-rs-0.22.11 | MIT |
| Cargo | cairo-sys-rs-0.22.9 | MIT |
| Cargo | camino-1.2.6 | MIT OR Apache-2.0 |
| Cargo | cargo-platform-0.3.3 | MIT OR Apache-2.0 |
| Cargo | cargo_metadata-0.23.1 | MIT |
| Cargo | cargo_toml-1.0.1 | Apache-2.0 OR MIT |
| Cargo | cc-1.14.0 | MIT OR Apache-2.0 |
| Cargo | cc-1.15.0 | MIT OR Apache-2.0 |
| Cargo | cesu8-1.1.0 | Apache-2.0/MIT |
| Cargo | cfb-0.14.0 | MIT |
| Cargo | cfg-expr-0.20.11 | MIT OR Apache-2.0 |
| Cargo | cfg-if-1.0.5 | MIT OR Apache-2.0 |
| Cargo | chacha20-0.10.2 | MIT OR Apache-2.0 |
| Cargo | chacha20poly1305-0.11.0 | Apache-2.0 OR MIT |
| Cargo | cipher-0.5.2 | MIT OR Apache-2.0 |
| Cargo | cmov-0.5.4 | Apache-2.0 OR MIT |
| Cargo | combine-4.6.10 | MIT |
| Cargo | concurrent-queue-2.5.0 | Apache-2.0 OR MIT |
| Cargo | const-oid-0.10.3 | Apache-2.0 OR MIT |
| Cargo | constant_time_eq-0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| Cargo | cookie-0.18.4 | MIT OR Apache-2.0 |
| Cargo | core-foundation-0.10.1 | MIT OR Apache-2.0 |
| Cargo | core-foundation-sys-0.8.7 | MIT OR Apache-2.0 |
| Cargo | core-graphics-0.25.0 | MIT OR Apache-2.0 |
| Cargo | core-graphics-types-0.2.0 | MIT OR Apache-2.0 |
| Cargo | cpubits-0.1.1 | MIT OR Apache-2.0 |
| Cargo | cpufeatures-0.3.2 | MIT OR Apache-2.0 |
| Cargo | crc32fast-1.5.6 | MIT OR Apache-2.0 |
| Cargo | crossbeam-channel-0.5.17 | MIT OR Apache-2.0 |
| Cargo | crossbeam-utils-0.8.23 | MIT OR Apache-2.0 |
| Cargo | crypto-bigint-0.7.12 | Apache-2.0 OR MIT |
| Cargo | crypto-common-0.2.2 | MIT OR Apache-2.0 |
| Cargo | cssparser-0.38.0 | MPL-2.0 |
| Cargo | cssparser-macros-0.7.1 | MPL-2.0 |
| Cargo | ctor-1.0.14 | Apache-2.0 OR MIT |
| Cargo | ctr-0.10.1 | MIT OR Apache-2.0 |
| Cargo | ctutils-0.4.9 | Apache-2.0 OR MIT |
| Cargo | curve25519-dalek-5.1.0 | BSD-3-Clause |
| Cargo | curve25519-dalek-derive-0.1.1 | MIT/Apache-2.0 |
| Cargo | darling-0.24.1 | MIT |
| Cargo | darling_core-0.24.1 | MIT |
| Cargo | darling_macro-0.24.1 | MIT |
| Cargo | dbus-0.9.12 | Apache-2.0/MIT |
| Cargo | der-0.8.3 | Apache-2.0 OR MIT |
| Cargo | deranged-0.5.9 | MIT OR Apache-2.0 |
| Cargo | derive_more-2.1.1 | MIT |
| Cargo | derive_more-impl-2.1.1 | MIT |
| Cargo | digest-0.11.3 | MIT OR Apache-2.0 |
| Cargo | dirs-7.0.0 | MIT OR Apache-2.0 |
| Cargo | dirs-sys-0.5.0 | MIT OR Apache-2.0 |
| Cargo | dispatch2-0.3.1 | Zlib OR Apache-2.0 OR MIT |
| Cargo | displaydoc-0.2.7 | MIT OR Apache-2.0 |
| Cargo | dlopen2-0.8.2 | MIT |
| Cargo | dlopen2_derive-0.4.3 | MIT |
| Cargo | dom_query-0.30.0 | MIT |
| Cargo | dpi-0.1.2 | Apache-2.0 AND MIT |
| Cargo | dtoa-1.0.11 | MIT OR Apache-2.0 |
| Cargo | dtoa-short-0.3.5 | MPL-2.0 |
| Cargo | dunce-1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| Cargo | dyn-clone-1.0.20 | MIT OR Apache-2.0 |
| Cargo | ecdsa-0.17.1 | Apache-2.0 OR MIT |
| Cargo | elliptic-curve-0.14.3 | Apache-2.0 OR MIT |
| Cargo | embed-resource-3.0.12 | MIT |
| Cargo | embed_plist-1.2.2 | MIT OR Apache-2.0 |
| Cargo | equivalent-1.0.3 | Apache-2.0 OR MIT |
| Cargo | erased-serde-0.4.11 | MIT OR Apache-2.0 |
| Cargo | errno-0.3.15 | MIT OR Apache-2.0 |
| Cargo | event-listener-5.4.2 | Apache-2.0 OR MIT |
| Cargo | event-listener-strategy-0.5.4 | Apache-2.0 OR MIT |
| Cargo | fastrand-2.5.0 | Apache-2.0 OR MIT |
| Cargo | fdeflate-0.3.7 | MIT OR Apache-2.0 |
| Cargo | ff-0.14.0 | MIT/Apache-2.0 |
| Cargo | fiat-crypto-0.3.0 | MIT OR Apache-2.0 OR BSD-1-Clause |
| Cargo | field-offset-0.3.6 | MIT OR Apache-2.0 |
| Cargo | find-msvc-tools-0.1.18 | MIT OR Apache-2.0 |
| Cargo | flate2-1.1.11 | MIT OR Apache-2.0 |
| Cargo | fnv-1.0.7 | Apache-2.0 / MIT |
| Cargo | foldhash-0.2.0 | Zlib |
| Cargo | foreign-types-0.5.0 | MIT/Apache-2.0 |
| Cargo | foreign-types-macros-0.2.4 | MIT/Apache-2.0 |
| Cargo | foreign-types-shared-0.3.1 | MIT/Apache-2.0 |
| Cargo | form_urlencoded-1.2.3 | MIT OR Apache-2.0 |
| Cargo | futures-channel-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-core-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-executor-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-io-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-macro-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-sink-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-task-0.3.34 | MIT OR Apache-2.0 |
| Cargo | futures-util-0.3.34 | MIT OR Apache-2.0 |
| Cargo | gdk-0.19.0 | MIT |
| Cargo | gdk-pixbuf-0.22.11 | MIT |
| Cargo | gdk-pixbuf-sys-0.22.9 | MIT |
| Cargo | gdk-sys-0.19.0 | MIT |
| Cargo | gdkwayland-sys-0.19.0 | MIT |
| Cargo | gdkx11-0.19.0 | MIT |
| Cargo | gdkx11-sys-0.19.0 | MIT |
| Cargo | getrandom-0.2.17 | MIT OR Apache-2.0 |
| Cargo | getrandom-0.3.4 | MIT OR Apache-2.0 |
| Cargo | getrandom-0.4.4 | MIT OR Apache-2.0 |
| Cargo | ghash-0.6.0 | Apache-2.0 OR MIT |
| Cargo | gio-0.22.11 | MIT |
| Cargo | gio-sys-0.22.11 | MIT |
| Cargo | glib-0.22.11 | MIT |
| Cargo | glib-macros-0.22.11 | MIT |
| Cargo | glib-sys-0.22.11 | MIT |
| Cargo | glob-0.3.4 | MIT OR Apache-2.0 |
| Cargo | gobject-sys-0.22.9 | MIT |
| Cargo | group-0.14.0 | MIT/Apache-2.0 |
| Cargo | gtk-0.19.0 | MIT |
| Cargo | gtk-sys-0.19.0 | MIT |
| Cargo | gtk3-macros-0.19.0 | MIT |
| Cargo | hashbrown-0.17.2 | MIT OR Apache-2.0 |
| Cargo | heck-0.5.0 | MIT OR Apache-2.0 |
| Cargo | hkdf-0.13.0 | MIT OR Apache-2.0 |
| Cargo | hmac-0.13.0 | MIT OR Apache-2.0 |
| Cargo | html5ever-0.40.1 | MIT OR Apache-2.0 |
| Cargo | http-1.6.0 | MIT OR Apache-2.0 |
| Cargo | http-body-1.1.0 | MIT |
| Cargo | http-body-util-0.1.5 | MIT |
| Cargo | httparse-1.10.1 | MIT OR Apache-2.0 |
| Cargo | hybrid-array-0.4.16 | MIT OR Apache-2.0 |
| Cargo | hyper-1.13.1 | MIT |
| Cargo | hyper-util-0.1.22 | MIT |
| Cargo | ico-0.6.0 | MIT |
| Cargo | icu_collections-2.4.0 | Unicode-3.0 |
| Cargo | icu_locale_core-2.4.0 | Unicode-3.0 |
| Cargo | icu_normalizer-2.4.0 | Unicode-3.0 |
| Cargo | icu_normalizer_data-2.4.0 | Unicode-3.0 |
| Cargo | icu_properties-2.4.0 | Unicode-3.0 |
| Cargo | icu_properties_data-2.4.0 | Unicode-3.0 |
| Cargo | icu_provider-2.4.0 | Unicode-3.0 |
| Cargo | ident_case-1.0.1 | MIT/Apache-2.0 |
| Cargo | idna-1.1.0 | MIT OR Apache-2.0 |
| Cargo | idna_adapter-1.2.2 | Apache-2.0 OR MIT |
| Cargo | if-addrs-0.14.0 | MIT OR BSD-3-Clause |
| Cargo | indexmap-2.15.0 | Apache-2.0 OR MIT |
| Cargo | infer-0.22.0 | MIT |
| Cargo | inout-0.2.6 | MIT OR Apache-2.0 |
| Cargo | ipnet-2.12.3 | MIT OR Apache-2.0 |
| Cargo | itoa-1.0.19 | MIT OR Apache-2.0 |
| Cargo | javascriptcore-rs-2.1.0 | MIT |
| Cargo | javascriptcore-rs-sys-2.1.0 | MIT |
| Cargo | jni-0.21.1 | MIT/Apache-2.0 |
| Cargo | jni-sys-0.3.1 | MIT OR Apache-2.0 |
| Cargo | jni-sys-0.4.1 | MIT OR Apache-2.0 |
| Cargo | jni-sys-macros-0.4.1 | MIT OR Apache-2.0 |
| Cargo | js-sys-0.3.107 | MIT OR Apache-2.0 |
| Cargo | json-patch-5.0.0 | MIT/Apache-2.0 |
| Cargo | jsonptr-0.8.2 | MIT OR Apache-2.0 |
| Cargo | keyboard-types-0.8.3 | MIT OR Apache-2.0 |
| Cargo | libappindicator-0.10.0 | Apache-2.0 OR MIT |
| Cargo | libappindicator-sys-0.10.0 | Apache-2.0 OR MIT |
| Cargo | libc-0.2.192 | MIT OR Apache-2.0 |
| Cargo | libdbus-sys-0.2.7 | Apache-2.0/MIT |
| Cargo | libloading-0.9.1 | ISC |
| Cargo | libredox-0.1.25 | MIT |
| Cargo | link-section-0.19.4 | Apache-2.0 OR MIT |
| Cargo | linux-raw-sys-0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | linux-raw-sys-0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | litemap-0.8.3 | Unicode-3.0 |
| Cargo | lock_api-0.4.14 | MIT OR Apache-2.0 |
| Cargo | log-0.4.35 | MIT OR Apache-2.0 |
| Cargo | markup5ever-0.40.0 | MIT OR Apache-2.0 |
| Cargo | memchr-2.8.4 | Unlicense OR MIT |
| Cargo | memoffset-0.9.1 | MIT |
| Cargo | mime-0.3.18 | MIT OR Apache-2.0 |
| Cargo | miniz_oxide-0.8.9 | MIT OR Zlib OR Apache-2.0 |
| Cargo | miniz_oxide-0.9.1 | MIT OR Zlib OR Apache-2.0 |
| Cargo | mio-1.2.6 | MIT |
| Cargo | muda-0.22.2 | Apache-2.0 OR MIT |
| Cargo | ndk-0.9.0 | MIT OR Apache-2.0 |
| Cargo | ndk-context-0.1.1 | MIT OR Apache-2.0 |
| Cargo | ndk-sys-0.6.0+11769913 | MIT OR Apache-2.0 |
| Cargo | new_debug_unreachable-1.0.6 | MIT |
| Cargo | num-conv-0.2.2 | MIT OR Apache-2.0 |
| Cargo | num-traits-0.2.19 | MIT OR Apache-2.0 |
| Cargo | num_enum-0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| Cargo | num_enum_derive-0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 |
| Cargo | objc2-0.6.5 | MIT |
| Cargo | objc2-app-kit-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-cloud-kit-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-data-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-foundation-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-graphics-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-image-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-location-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-core-text-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-encode-4.1.0 | MIT |
| Cargo | objc2-exception-helper-0.1.1 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-foundation-0.3.2 | MIT |
| Cargo | objc2-io-surface-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-quartz-core-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-ui-kit-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-user-notifications-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | objc2-web-kit-0.3.2 | Zlib OR Apache-2.0 OR MIT |
| Cargo | once_cell-1.21.4 | MIT OR Apache-2.0 |
| Cargo | option-ext-0.2.0 | MPL-2.0 |
| Cargo | p256-0.14.0 | Apache-2.0 OR MIT |
| Cargo | pango-0.22.9 | MIT |
| Cargo | pango-sys-0.22.11 | MIT |
| Cargo | parking-2.2.1 | Apache-2.0 OR MIT |
| Cargo | parking_lot-0.12.5 | MIT OR Apache-2.0 |
| Cargo | parking_lot_core-0.9.12 | MIT OR Apache-2.0 |
| Cargo | percent-encoding-2.3.2 | MIT OR Apache-2.0 |
| Cargo | phf-0.14.0 | MIT |
| Cargo | phf_codegen-0.14.0 | MIT |
| Cargo | phf_generator-0.14.0 | MIT |
| Cargo | phf_macros-0.14.0 | MIT |
| Cargo | phf_shared-0.14.0 | MIT |
| Cargo | pin-project-lite-0.2.19 | Apache-2.0 OR MIT |
| Cargo | pkcs8-0.11.0 | Apache-2.0 OR MIT |
| Cargo | pkg-config-0.3.34 | MIT OR Apache-2.0 |
| Cargo | plist-1.10.5 | MIT |
| Cargo | png-0.18.1 | MIT OR Apache-2.0 |
| Cargo | poly1305-0.9.1 | Apache-2.0 OR MIT |
| Cargo | polyval-0.7.3 | Apache-2.0 OR MIT |
| Cargo | potential_utf-0.1.6 | Unicode-3.0 |
| Cargo | powerfmt-0.2.1 | MIT OR Apache-2.0 |
| Cargo | precomputed-hash-0.1.1 | MIT |
| Cargo | primefield-0.14.0 | Apache-2.0 OR MIT |
| Cargo | primeorder-0.14.0 | Apache-2.0 OR MIT |
| Cargo | proc-macro-crate-3.5.0 | MIT OR Apache-2.0 |
| Cargo | proc-macro2-1.0.107 | MIT OR Apache-2.0 |
| Cargo | quick-xml-0.42.0 | MIT |
| Cargo | quote-1.0.47 | MIT OR Apache-2.0 |
| Cargo | r-efi-5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| Cargo | r-efi-7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| Cargo | rand_core-0.10.1 | MIT OR Apache-2.0 |
| Cargo | raw-window-handle-0.6.2 | MIT OR Apache-2.0 OR Zlib |
| Cargo | redox_syscall-0.5.18 | MIT |
| Cargo | redox_users-0.5.3 | MIT |
| Cargo | regex-1.13.2 | MIT OR Apache-2.0 |
| Cargo | regex-automata-0.4.19 | MIT OR Apache-2.0 |
| Cargo | regex-syntax-0.8.12 | MIT OR Apache-2.0 |
| Cargo | reqwest-0.13.5 | MIT OR Apache-2.0 |
| Cargo | ring-0.17.14 | Apache-2.0 AND ISC |
| Cargo | rustc-hash-2.1.4 | Apache-2.0 OR MIT |
| Cargo | rustc_version-0.4.1 | MIT OR Apache-2.0 |
| Cargo | rustix-0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | rustix-1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | rustversion-1.0.23 | MIT OR Apache-2.0 |
| Cargo | same-file-1.0.6 | Unlicense/MIT |
| Cargo | schemars-0.8.22 | MIT |
| Cargo | schemars_derive-0.8.22 | MIT |
| Cargo | scopeguard-1.2.0 | MIT OR Apache-2.0 |
| Cargo | sec1-0.8.1 | Apache-2.0 OR MIT |
| Cargo | selectors-0.41.0 | MPL-2.0 |
| Cargo | semver-1.0.28 | MIT OR Apache-2.0 |
| Cargo | serde-1.0.230 | MIT OR Apache-2.0 |
| Cargo | serde-untagged-0.1.9 | MIT OR Apache-2.0 |
| Cargo | serde_core-1.0.230 | MIT OR Apache-2.0 |
| Cargo | serde_derive-1.0.230 | MIT OR Apache-2.0 |
| Cargo | serde_derive_internals-0.29.1 | MIT OR Apache-2.0 |
| Cargo | serde_json-1.0.157 | MIT OR Apache-2.0 |
| Cargo | serde_repr-0.1.21 | MIT OR Apache-2.0 |
| Cargo | serde_spanned-1.1.3 | MIT OR Apache-2.0 |
| Cargo | serde_with-3.25.0 | MIT OR Apache-2.0 |
| Cargo | serde_with_macros-3.25.0 | MIT OR Apache-2.0 |
| Cargo | serdect-0.4.3 | Apache-2.0 OR MIT |
| Cargo | serialize-to-javascript-0.1.2 | MIT OR Apache-2.0 |
| Cargo | serialize-to-javascript-impl-0.1.2 | MIT OR Apache-2.0 |
| Cargo | servo_arc-0.5.0 | MIT OR Apache-2.0 |
| Cargo | sha2-0.11.3 | MIT OR Apache-2.0 |
| Cargo | shlex-2.0.1 | MIT OR Apache-2.0 |
| Cargo | signature-3.0.0 | Apache-2.0 OR MIT |
| Cargo | simd-adler32-0.3.10 | MIT |
| Cargo | siphasher-1.0.5 | MIT OR Apache-2.0 |
| Cargo | slab-0.4.12 | MIT |
| Cargo | smallvec-1.16.7 | MIT OR Apache-2.0 |
| Cargo | snow-0.10.3 | Apache-2.0 OR MIT |
| Cargo | socket2-0.6.7 | MIT OR Apache-2.0 |
| Cargo | soup3-0.9.0 | MIT |
| Cargo | soup3-sys-0.9.0 | MIT |
| Cargo | spki-0.8.1 | Apache-2.0 OR MIT |
| Cargo | stable_deref_trait-1.2.1 | MIT OR Apache-2.0 |
| Cargo | static_vcruntime-3.0.0 | MIT OR Apache-2.0 OR Zlib |
| Cargo | string_cache-0.11.0 | MIT OR Apache-2.0 |
| Cargo | string_cache_codegen-0.11.2 | MIT OR Apache-2.0 |
| Cargo | strsim-0.11.1 | MIT |
| Cargo | subtle-2.6.1 | BSD-3-Clause |
| Cargo | swift-rs-1.0.9 | MIT OR Apache-2.0 |
| Cargo | syn-2.0.119 | MIT OR Apache-2.0 |
| Cargo | syn-3.0.10 | MIT OR Apache-2.0 |
| Cargo | sync_wrapper-1.0.3 | Apache-2.0 |
| Cargo | synstructure-0.14.0 | MIT |
| Cargo | system-deps-7.0.8 | MIT OR Apache-2.0 |
| Cargo | system-deps-9.0.1 | MIT OR Apache-2.0 |
| Cargo | tao-0.38.0 | Apache-2.0 |
| Cargo | tao-macros-0.1.4 | MIT OR Apache-2.0 |
| Cargo | target-lexicon-0.13.5 | Apache-2.0 WITH LLVM-exception |
| Cargo | tauri-2.13.1 | Apache-2.0 OR MIT |
| Cargo | tauri-build-2.8.1 | Apache-2.0 OR MIT |
| Cargo | tauri-codegen-2.8.1 | Apache-2.0 OR MIT |
| Cargo | tauri-macros-2.8.1 | Apache-2.0 OR MIT |
| Cargo | tauri-runtime-2.13.1 | Apache-2.0 OR MIT |
| Cargo | tauri-runtime-wry-2.14.0 | Apache-2.0 OR MIT |
| Cargo | tauri-utils-2.11.1 | Apache-2.0 OR MIT |
| Cargo | tauri-winres-0.3.7 | MIT |
| Cargo | tendril-0.5.1 | MIT OR Apache-2.0 |
| Cargo | thiserror-1.0.69 | MIT OR Apache-2.0 |
| Cargo | thiserror-2.0.21 | MIT OR Apache-2.0 |
| Cargo | thiserror-impl-1.0.69 | MIT OR Apache-2.0 |
| Cargo | thiserror-impl-2.0.21 | MIT OR Apache-2.0 |
| Cargo | time-0.3.55 | MIT OR Apache-2.0 |
| Cargo | time-core-0.1.9 | MIT OR Apache-2.0 |
| Cargo | time-macros-0.2.32 | MIT OR Apache-2.0 |
| Cargo | tinystr-0.8.5 | Unicode-3.0 |
| Cargo | tokio-1.54.2 | MIT |
| Cargo | tokio-util-0.7.20 | MIT |
| Cargo | toml-1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| Cargo | toml_datetime-1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| Cargo | toml_edit-0.25.21+spec-1.1.0 | MIT OR Apache-2.0 |
| Cargo | toml_parser-1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| Cargo | toml_writer-1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| Cargo | tower-0.5.3 | MIT |
| Cargo | tower-http-0.6.11 | MIT |
| Cargo | tower-layer-0.3.3 | MIT |
| Cargo | tower-service-0.3.3 | MIT |
| Cargo | tracing-0.1.44 | MIT |
| Cargo | tracing-core-0.1.36 | MIT |
| Cargo | tray-icon-0.27.0 | MIT OR Apache-2.0 |
| Cargo | try-lock-0.2.5 | MIT |
| Cargo | typeid-1.0.3 | MIT OR Apache-2.0 |
| Cargo | typenum-1.20.1 | MIT OR Apache-2.0 |
| Cargo | unicode-ident-1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| Cargo | unicode-segmentation-1.14.0 | MIT OR Apache-2.0 |
| Cargo | universal-hash-0.6.1 | MIT OR Apache-2.0 |
| Cargo | untrusted-0.9.0 | ISC |
| Cargo | url-2.5.9 | MIT OR Apache-2.0 |
| Cargo | urlpattern-0.6.0 | MIT |
| Cargo | utf8_iter-1.1.0 | Apache-2.0 OR MIT |
| Cargo | utf_types-1.0.0 | Apache-2.0 OR MIT |
| Cargo | uuid-1.29.3 | Apache-2.0 OR MIT |
| Cargo | version-compare-0.2.1 | MIT |
| Cargo | version_check-0.9.5 | MIT/Apache-2.0 |
| Cargo | vswhom-0.1.0 | MIT |
| Cargo | vswhom-sys-0.1.3 | MIT |
| Cargo | walkdir-2.5.1 | Unlicense/MIT |
| Cargo | want-0.3.2 | MIT |
| Cargo | wasi-0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | wasip2-1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | wasm-bindgen-0.2.130 | MIT OR Apache-2.0 |
| Cargo | wasm-bindgen-futures-0.4.80 | MIT OR Apache-2.0 |
| Cargo | wasm-bindgen-macro-0.2.130 | MIT OR Apache-2.0 |
| Cargo | wasm-bindgen-macro-support-0.2.130 | MIT OR Apache-2.0 |
| Cargo | wasm-bindgen-shared-0.2.130 | MIT OR Apache-2.0 |
| Cargo | wasm-streams-0.5.0 | MIT OR Apache-2.0 |
| Cargo | web-sys-0.3.107 | MIT OR Apache-2.0 |
| Cargo | web-time-1.1.0 | MIT OR Apache-2.0 |
| Cargo | web_atoms-0.3.0 | MIT OR Apache-2.0 |
| Cargo | webkit2gtk-3.1.0 | MIT |
| Cargo | webkit2gtk-sys-3.1.0 | MIT |
| Cargo | webview2-com-0.39.1 | MIT |
| Cargo | webview2-com-macros-0.8.1 | MIT |
| Cargo | webview2-com-sys-0.39.1 | MIT |
| Cargo | winapi-0.3.9 | MIT/Apache-2.0 |
| Cargo | winapi-i686-pc-windows-gnu-0.4.0 | MIT/Apache-2.0 |
| Cargo | winapi-util-0.1.11 | Unlicense OR MIT |
| Cargo | winapi-x86_64-pc-windows-gnu-0.4.0 | MIT/Apache-2.0 |
| Cargo | window-vibrancy-0.8.1 | Apache-2.0 OR MIT |
| Cargo | windows-0.62.2 | MIT OR Apache-2.0 |
| Cargo | windows-collections-0.3.2 | MIT OR Apache-2.0 |
| Cargo | windows-core-0.62.2 | MIT OR Apache-2.0 |
| Cargo | windows-future-0.3.2 | MIT OR Apache-2.0 |
| Cargo | windows-implement-0.60.2 | MIT OR Apache-2.0 |
| Cargo | windows-interface-0.59.3 | MIT OR Apache-2.0 |
| Cargo | windows-link-0.101.0 | MIT OR Apache-2.0 |
| Cargo | windows-link-0.2.1 | MIT OR Apache-2.0 |
| Cargo | windows-numerics-0.3.1 | MIT OR Apache-2.0 |
| Cargo | windows-result-0.4.1 | MIT OR Apache-2.0 |
| Cargo | windows-strings-0.5.1 | MIT OR Apache-2.0 |
| Cargo | windows-sys-0.101.0 | MIT OR Apache-2.0 |
| Cargo | windows-sys-0.45.0 | MIT OR Apache-2.0 |
| Cargo | windows-sys-0.52.0 | MIT OR Apache-2.0 |
| Cargo | windows-sys-0.59.0 | MIT OR Apache-2.0 |
| Cargo | windows-sys-0.61.2 | MIT OR Apache-2.0 |
| Cargo | windows-targets-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows-targets-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows-threading-0.2.1 | MIT OR Apache-2.0 |
| Cargo | windows-version-0.1.7 | MIT OR Apache-2.0 |
| Cargo | windows_aarch64_gnullvm-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_aarch64_gnullvm-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_aarch64_msvc-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_aarch64_msvc-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_i686_gnu-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_i686_gnu-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_i686_gnullvm-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_i686_msvc-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_i686_msvc-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_gnu-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_gnu-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_gnullvm-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_gnullvm-0.52.6 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_msvc-0.42.2 | MIT OR Apache-2.0 |
| Cargo | windows_x86_64_msvc-0.52.6 | MIT OR Apache-2.0 |
| Cargo | winnow-1.0.5 | MIT |
| Cargo | winreg-0.56.0 | MIT |
| Cargo | wit-bindgen-0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| Cargo | wnaf-0.14.1 | Apache-2.0 OR MIT |
| Cargo | writeable-0.6.4 | Unicode-3.0 |
| Cargo | wry-0.58.2 | Apache-2.0 OR MIT |
| Cargo | x11-2.21.0 | MIT |
| Cargo | x11-dl-2.21.0 | MIT |
| Cargo | yoke-0.8.4 | Unicode-3.0 |
| Cargo | yoke-derive-0.8.4 | Unicode-3.0 |
| Cargo | zerofrom-0.1.8 | Unicode-3.0 |
| Cargo | zerofrom-derive-0.1.8 | Unicode-3.0 |
| Cargo | zeroize-1.9.2 | Apache-2.0 OR MIT |
| Cargo | zerotrie-0.2.5 | Unicode-3.0 |
| Cargo | zerovec-0.11.9 | Unicode-3.0 |
| Cargo | zerovec-derive-0.11.7 | Unicode-3.0 |
| Cargo | zlib-rs-0.6.9 | Zlib |
| Cargo | zmij-1.0.23 | MIT |
| npm | @esbuild/aix-ppc64-0.28.2 | MIT |
| npm | @esbuild/android-arm-0.28.2 | MIT |
| npm | @esbuild/android-arm64-0.28.2 | MIT |
| npm | @esbuild/android-x64-0.28.2 | MIT |
| npm | @esbuild/darwin-arm64-0.28.2 | MIT |
| npm | @esbuild/darwin-x64-0.28.2 | MIT |
| npm | @esbuild/freebsd-arm64-0.28.2 | MIT |
| npm | @esbuild/freebsd-x64-0.28.2 | MIT |
| npm | @esbuild/linux-arm-0.28.2 | MIT |
| npm | @esbuild/linux-arm64-0.28.2 | MIT |
| npm | @esbuild/linux-ia32-0.28.2 | MIT |
| npm | @esbuild/linux-loong64-0.28.2 | MIT |
| npm | @esbuild/linux-mips64el-0.28.2 | MIT |
| npm | @esbuild/linux-ppc64-0.28.2 | MIT |
| npm | @esbuild/linux-riscv64-0.28.2 | MIT |
| npm | @esbuild/linux-s390x-0.28.2 | MIT |
| npm | @esbuild/linux-x64-0.28.2 | MIT |
| npm | @esbuild/netbsd-arm64-0.28.2 | MIT |
| npm | @esbuild/netbsd-x64-0.28.2 | MIT |
| npm | @esbuild/openbsd-arm64-0.28.2 | MIT |
| npm | @esbuild/openbsd-x64-0.28.2 | MIT |
| npm | @esbuild/openharmony-arm64-0.28.2 | MIT |
| npm | @esbuild/sunos-x64-0.28.2 | MIT |
| npm | @esbuild/win32-arm64-0.28.2 | MIT |
| npm | @esbuild/win32-ia32-0.28.2 | MIT |
| npm | @esbuild/win32-x64-0.28.2 | MIT |
| npm | @rollup/rollup-android-arm-eabi-4.71.1 | MIT |
| npm | @rollup/rollup-android-arm64-4.71.1 | MIT |
| npm | @rollup/rollup-android-x64-4.71.1 | MIT |
| npm | @rollup/rollup-darwin-arm64-4.71.1 | MIT |
| npm | @rollup/rollup-darwin-x64-4.71.1 | MIT |
| npm | @rollup/rollup-freebsd-arm64-4.71.1 | MIT |
| npm | @rollup/rollup-freebsd-x64-4.71.1 | MIT |
| npm | @rollup/rollup-linux-arm-gnueabihf-4.71.1 | MIT |
| npm | @rollup/rollup-linux-arm-musleabihf-4.71.1 | MIT |
| npm | @rollup/rollup-linux-arm64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-arm64-musl-4.71.1 | MIT |
| npm | @rollup/rollup-linux-loong64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-loong64-musl-4.71.1 | MIT |
| npm | @rollup/rollup-linux-ppc64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-ppc64-musl-4.71.1 | MIT |
| npm | @rollup/rollup-linux-riscv64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-riscv64-musl-4.71.1 | MIT |
| npm | @rollup/rollup-linux-s390x-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-x64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-linux-x64-musl-4.71.1 | MIT |
| npm | @rollup/rollup-openbsd-x64-4.71.1 | MIT |
| npm | @rollup/rollup-openharmony-arm64-4.71.1 | MIT |
| npm | @rollup/rollup-win32-arm64-msvc-4.71.1 | MIT |
| npm | @rollup/rollup-win32-ia32-msvc-4.71.1 | MIT |
| npm | @rollup/rollup-win32-x64-gnu-4.71.1 | MIT |
| npm | @rollup/rollup-win32-x64-msvc-4.71.1 | MIT |
| npm | @tauri-apps/api-2.13.0 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-darwin-arm64-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-darwin-x64-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm-gnueabihf-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm64-gnu-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-arm64-musl-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-riscv64-gnu-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-x64-gnu-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-linux-x64-musl-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-arm64-msvc-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-ia32-msvc-2.13.1 | Apache-2.0 OR MIT |
| npm | @tauri-apps/cli-win32-x64-msvc-2.13.1 | Apache-2.0 OR MIT |
| npm | @types/estree-1.0.11 | MIT |
| npm | esbuild-0.28.2 | MIT |
| npm | fdir-6.5.0 | MIT |
| npm | fsevents-2.3.3 | MIT |
| npm | nanoid-3.3.20 | MIT |
| npm | picocolors-1.1.1 | ISC |
| npm | picomatch-4.0.7 | MIT |
| npm | postcss-8.5.35 | MIT |
| npm | react-19.3.1 | MIT |
| npm | react-dom-19.3.1 | MIT |
| npm | rollup-4.71.1 | MIT |
| npm | scheduler-0.28.0 | MIT |
| npm | source-map-js-1.3.0 | BSD-3-Clause |
| npm | tinyglobby-0.2.17 | MIT |
| npm | vite-7.3.8 | MIT |

use std::env;
use std::path::PathBuf;

fn main() {
    let lib = pkg_config::Config::new()
        .atleast_version("3.0")
        .probe("gmime-3.0")
        .expect("GMime 3.0 not found via pkg-config");

    println!("cargo:rerun-if-changed=wrapper.h");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_args(
            lib.include_paths
                .iter()
                .map(|path| format!("-I{}", path.display())),
        )
        .allowlist_function("g_mime_init")
        .allowlist_function("g_mime_stream_mem_new_with_buffer")
        .allowlist_function("g_mime_parser_new_with_stream")
        .allowlist_function("g_mime_parser_construct_message")
        .allowlist_function("g_mime_object_get_header")
        .allowlist_function("g_object_unref")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("unable to generate GMime bindings");

    bindings
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("gmime.rs"))
        .expect("unable to write GMime bindings");
}

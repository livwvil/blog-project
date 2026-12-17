fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = "proto/blog.proto";
    println!("cargo:rerun-if-changed={schema}");

    tonic_build::configure()
        .build_client(true)
        .build_server(true)
        .emit_rerun_if_changed(false)
        .compile(&[schema], &["proto"])?;

    Ok(())
}

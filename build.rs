fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(false)
        .protoc_arg("-I=./")
        .compile_protos(
            &["proto/Olvid-Bot-Protobuf/olvid/daemon/services/v1/command_service.proto"],
            &["proto/Olvid-Bot-Protobuf"],
        )?;

    Ok(())
}

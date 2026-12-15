use prost::Message;
use prost_types::FileDescriptorSet;
use std::{env, error::Error, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=proto");
    println!("cargo:rerun-if-changed=buf.yaml");
    println!("cargo:rerun-if-changed=buf.lock");

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let descriptor_path = out_dir.join("lmspec.binpb");

    let status = Command::new("buf")
        .args(["build", "--as-file-descriptor-set", "-o"])
        .arg(&descriptor_path)
        .status()?;

    if !status.success() {
        return Err("Buf schema compilation failed".into());
    }

    let descriptors = FileDescriptorSet::decode(fs::read(&descriptor_path)?.as_slice())?;

    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .skip_debug([".lmspec.common.v1.AuthorizationPackage"])
        // Retain existing generated Rust enum variant types.
        .type_attribute(
            "lmspec.files.v1.DownloadFileResponse.payload",
            "#[allow(clippy::large_enum_variant)]",
        )
        .type_attribute(
            "lmspec.sync.v1.ResourceChange.change",
            "#[allow(clippy::large_enum_variant)]",
        )
        .compile_fds(descriptors)?;

    Ok(())
}

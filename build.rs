use prost::Message;
use prost_types::FileDescriptorSet;
use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    process::Command,
};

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

    let descriptors =
        FileDescriptorSet::decode(fs::read(&descriptor_path)?.as_slice())?;

    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_fds(descriptors)?;

    Ok(())
}

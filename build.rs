fn main() -> anyhow::Result<()> {
    // Use vendored protoc to avoid building C++ protobuf via autotools
    let protoc_path = protoc_bin_vendored::protoc_bin_path()?;
    unsafe {
        std::env::set_var("PROTOC", protoc_path);
    }

    // build protos
    #[allow(unused_mut)]
    let mut builder = tonic_prost_build::configure();

    // check `tonic-client` feature
    #[cfg(not(feature = "tonic-client"))]
    {
        println!("cargo:warning=gRPC client code disabled");
    }
    #[cfg(feature = "tonic-client")]
    {
        builder = builder.build_client(true);
        println!("cargo:warning=gRPC client code enabled");
    }

    // check `tonic-server` feature
    #[cfg(not(feature = "tonic-server"))]
    {
        println!("cargo:warning=gRPC server code disabled");
    }
    #[cfg(feature = "tonic-server")]
    {
        builder = builder.build_server(true);
        println!("cargo:warning=gRPC server code enabled");
    }

    // build
    builder.compile_protos(&["proto/geyser.proto"], &["proto"])?;

    Ok(())
}

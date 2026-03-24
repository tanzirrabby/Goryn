fn main() {
    tonic_build::configure()
        .build_server(true)
        .compile_protos(&["../proto/user.proto"], &["../proto"])
        .expect("failed to compile protos");
}

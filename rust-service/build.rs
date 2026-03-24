fn main() {
    let protoc_path =
        protoc_bin_vendored::protoc_bin_path().expect("failed to fetch vendored protoc");
    std::env::set_var("PROTOC", protoc_path);

    tonic_build::configure()
        .build_server(true)
        .compile_protos(&["../proto/user.proto"], &["../proto"])
        .expect("failed to compile protos");
}

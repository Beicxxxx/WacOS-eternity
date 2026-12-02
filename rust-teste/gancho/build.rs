// Os mesmos parâmetros de ligação da carregadora em C++ (build.cmd, "janelas"): sem a CRT, entrada direto na
// DllMain e determinística (/Brepro), para o mesmo código dar sempre o mesmo arquivo.
fn main() {
    println!("cargo:rustc-cdylib-link-arg=/NODEFAULTLIB");
    println!("cargo:rustc-cdylib-link-arg=/ENTRY:DllMain");
    println!("cargo:rustc-cdylib-link-arg=/Brepro");
    println!("cargo:rerun-if-changed=build.rs");
}

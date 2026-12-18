//! App-Icon als Ressource 1 einbetten (gpui laedt das Fenster-Icon aus Ressource 1).

fn main() {
    let rc = "../../assets/icon/app.rc";
    println!("cargo:rerun-if-changed={rc}");
    println!("cargo:rerun-if-changed=../../assets/icon/app.ico");
    embed_resource::compile(rc, embed_resource::NONE).manifest_optional().unwrap();
}

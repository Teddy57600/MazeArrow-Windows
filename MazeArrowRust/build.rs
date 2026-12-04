// Intègre à l'exécutable l'icône (la même que celle de la version .NET) et les informations de version.
fn main() {
    println!("cargo:rerun-if-changed=../MazeArrow/Assets/MazeArrow.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../MazeArrow/Assets/MazeArrow.ico");
    res.set("ProductName", "MazeArrow (Rust)");
    res.set("FileDescription", "MazeArrow (Rust)");
    res.set("LegalCopyright", "MazeArrow");
    res.compile().expect("ressources Windows");
}

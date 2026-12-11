fn main() {
    slint_build::compile("ui/main.slint")
        .expect("Não foi possível compilar a interface Slint");
}

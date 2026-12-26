// Exercício 70: Mostrando uma struct
//
// O Rust não sabe como mostrar um tipo seu. Com #[derive(Debug)] em cima da
// struct, ele cria sozinho uma versão para programadores, mostrada com {:?}.
//
// Saída esperada:
//   Ponto { x: 1, y: 2 }

#[derive(Debug)]
struct Ponto {
    x: i32,
    y: i32,
}

fn main() {
    let ponto = Ponto { x: 1, y: 2 };
    println!("{ponto:?}");
}

// Exercício 41: Cada valor tem um dono
//
// Esta é a ideia mais importante do Rust: cada valor tem um só dono. Guardar
// um String em outra variável passa a posse para ela, e a primeira deixa de
// valer. Números e outros tipos simples são copiados, e não passam por isso.
//
// String::from cria um texto que tem dono. O método clone faz uma cópia dele.
//
// Saída esperada:
//   Rex e Rex

fn main() {
    let cachorro = String::from("Rex");
    let copia = cachorro.clone();
    println!("{cachorro} e {copia}");
}

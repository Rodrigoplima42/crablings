// Exercício 12: Uma letra ou um texto
//
// Um char é uma única letra ou símbolo e vai entre aspas simples: 'a'. Um
// texto vai entre aspas duplas, "a", mesmo que só tenha uma letra. Para o
// Rust, são tipos diferentes.

fn main() {
    let inicial: char = "R";
    teste::igual!(inicial, 'R');
}

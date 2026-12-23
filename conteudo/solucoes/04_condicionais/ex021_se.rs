// Exercício 21: Se
//
// O if roda um bloco só quando a condição é verdadeira. O else, se houver,
// roda quando ela é falsa. A condição não precisa de parênteses.
//
// Um = sozinho guarda um valor. Para perguntar se é igual, são dois.
//
// Saída esperada:
//   Acertou!

fn main() {
    let segredo = 7;
    let palpite = 7;
    if palpite == segredo {
        println!("Acertou!");
    } else {
        println!("Errou!");
    }
}

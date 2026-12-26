// Exercício 53: As letras de um texto
//
// Não dá para pedir uma letra pela posição, como em texto[0], porque algumas
// ocupam mais espaço que outras na memória. O chars percorre as letras, e o
// nth pega a de uma posição, a partir do zero.
//
// Como a posição pode não existir, o nth devolve um "talvez". O unwrap abre
// esse talvez e derruba o programa se não houver nada dentro.

fn main() {
    let palavra = "água";
    let primeira = palavra.chars().nth(0).unwrap();
    teste::igual!(primeira, 'á');
}

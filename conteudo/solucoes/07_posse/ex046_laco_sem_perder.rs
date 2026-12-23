// Exercício 46: O laço que leva tudo embora
//
// Um for em cima de uma lista passa a posse dela para o laço. Para só olhar os
// itens, percorra uma referência.
//
// vec! cria uma lista. Ela aparece com calma daqui a pouco.
//
// Saída esperada:
//   Ana
//   Bia
//   Total: 2

fn main() {
    let nomes = vec!["Ana", "Bia"];
    for nome in &nomes {
        println!("{nome}");
    }
    println!("Total: {}", nomes.len());
}

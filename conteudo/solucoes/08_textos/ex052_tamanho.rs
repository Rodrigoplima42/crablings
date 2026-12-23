// Exercício 52: Quantas letras há
//
// O len de um texto conta bytes, que são o espaço que ele ocupa. Letras com
// acento ocupam mais de um. Para contar letras, percorra-as com chars e
// conte-as com count.

fn main() {
    let palavra = "pão";
    let letras = palavra.chars().count();
    teste::igual!(letras, 3);
}

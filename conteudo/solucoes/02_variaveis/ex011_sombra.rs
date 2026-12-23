// Exercício 11: O mesmo nome, outra vez
//
// Uma variável não muda de tipo, nem com mut. Mas você pode criar outra com o
// mesmo nome, usando let de novo. Dali em diante vale a nova.
//
// É útil para transformar um valor sem inventar nomes como idade_texto e
// idade_numero. O parse, com o unwrap, faz de um texto um número.

fn main() {
    let idade = "30";
    let idade = idade.parse::<i32>().unwrap();
    teste::igual!(idade + 1, 31);
}

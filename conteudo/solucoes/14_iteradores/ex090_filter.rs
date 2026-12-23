// Exercício 90: Escolhendo itens
//
// O filter fica só com os itens para os quais a closure dá true. Ela recebe
// uma referência a cada item. Como o iter já percorre referências, aqui n é
// uma referência a uma referência, e são precisos dois asteriscos para chegar
// ao número.

fn main() {
    let numeros = vec![5, 12, 8, 21];
    let grandes: Vec<&i32> = numeros.iter().filter(|n| **n > 10).collect();
    teste::igual!(grandes, vec![&12, &21]);
}

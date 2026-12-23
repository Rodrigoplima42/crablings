// Exercício 74: Abrindo o talvez
//
// Um Option não é o valor: ele pode estar vazio. Para usar o que há dentro,
// trate os dois casos com um match:
//
//   Some(nome) => usa o valor
//   None => decide o que fazer sem ele

fn com_bonus(pontos: Option<i32>) -> i32 {
    match pontos {
        Some(valor) => valor + 10,
        None => 0,
    }
}

fn main() {
    teste::igual!(com_bonus(Some(5)), 15);
    teste::igual!(com_bonus(None), 0);
}

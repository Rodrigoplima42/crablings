// Exercício 73: Talvez haja um valor
//
// O Rust não tem um "nada" que cabe em qualquer lugar. Quando um valor pode
// faltar, o tipo diz isso: Option<i32> é ou Some(numero) ou None.

fn primeiro_par(numeros: &[i32]) -> Option<i32> {
    for &numero in numeros {
        if numero % 2 == 0 {
            return Some(numero);
        }
    }
    None
}

fn main() {
    teste::igual!(primeiro_par(&[3, 8, 6]), Some(8));
    teste::igual!(primeiro_par(&[3, 5]), None);
}

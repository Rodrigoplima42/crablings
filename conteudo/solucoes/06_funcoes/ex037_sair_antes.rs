// Exercício 37: Saindo antes do fim
//
// O return encerra a função na hora e devolve o valor. É útil para resolver
// logo os casos especiais.

fn dividir(total: i32, pessoas: i32) -> i32 {
    if pessoas == 0 {
        return 0;
    }
    total / pessoas
}

fn main() {
    teste::igual!(dividir(10, 2), 5);
    teste::igual!(dividir(10, 0), 0);
}

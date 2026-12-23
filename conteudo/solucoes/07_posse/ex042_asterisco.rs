// Exercício 42: O valor por trás da referência
//
// Uma referência aponta para o valor, mas não é o valor. O asterisco segue a
// referência até ele: se n é um &mut i32, *n é o número.
//
// Ao chamar um método, como texto.push('!'), o Rust faz isso sozinho.

fn dobrar(numero: &mut i32) {
    *numero *= 2;
}

fn main() {
    let mut pontos = 21;
    dobrar(&mut pontos);
    teste::igual!(pontos, 42);
}

// Exercício 55: De texto para número
//
// O parse tenta fazer de um texto um número. Ele não aceita nada além do
// número: nem um espaço sobrando. O trim tira os espaços das pontas.

fn main() {
    let digitado = " 42 ";
    let numero: i32 = digitado.trim().parse().unwrap();
    teste::igual!(numero, 42);
}

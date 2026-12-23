// Exercício 28: Repetir até achar
//
// O loop repete para sempre, até encontrar um break. Se o break vier com um
// valor, é ele que o loop devolve.
//
// Este procura o primeiro número cujo quadrado passa de 200.

fn main() {
    let mut numero = 0;
    let achado = loop {
        numero += 1;
        if numero * numero > 200 {
            break numero;
        }
    };
    teste::igual!(achado, 15);
}

// Exercício 100: Mandando mensagens
//
// Um canal liga threads: quem tem o envio manda com send, e quem tem a chegada
// recebe. Para várias threads mandarem, cada uma ganha um clone do envio.
//
// O for na chegada só acaba quando todos os envios deixam de existir. O drop
// joga um valor fora antes da hora.

use std::sync::mpsc;
use std::thread;

fn main() {
    let (envio, chegada) = mpsc::channel();
    for numero in 1..=3 {
        let envio = envio.clone();
        thread::spawn(move || envio.send(numero * 10).unwrap());
    }
    drop(envio);

    let mut soma = 0;
    for valor in chegada {
        soma += valor;
    }
    teste::igual!(soma, 60);
}

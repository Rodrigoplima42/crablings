// Exercício 24: Escolhendo entre valores
//
// O match compara um valor com várias opções e roda a que combinar. Ele exige
// que todos os casos possíveis sejam tratados. O sublinhado, _, vale para
// "qualquer outro".
//
// Saída esperada:
//   Outro dia

fn main() {
    let dia = 3;
    match dia {
        1 => println!("Domingo"),
        7 => println!("Sábado"),
        _ => println!("Outro dia"),
    }
}

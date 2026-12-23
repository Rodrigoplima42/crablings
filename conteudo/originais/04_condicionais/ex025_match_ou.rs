// Exercício 25: Duas opções no mesmo caso
//
// Em um match, uma barra só, |, junta opções que fazem a mesma coisa. O ||
// é outra coisa: ele junta condições que dão true ou false.
//
// O match também dá um valor, como o if.

fn main() {
    let dia = 7;
    let tipo = match dia {
        1 || 7 => "descanso",
        _ => "trabalho",
    };
    teste::igual!(tipo, "descanso");
}

// Exercício 86: Mostrando do seu jeito
//
// O {} do println! usa um trait chamado Display. Diferente do Debug, ele não
// tem derive: você escreve como o tipo aparece para as pessoas. Dentro dele, o
// write! funciona como um println! que escreve em f.
//
// Saída esperada:
//   R$ 12,50

use std::fmt;

struct Dinheiro {
    centavos: u32,
}

impl fmt::Display for Dinheiro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "R$ {},{:02}", self.centavos / 100, self.centavos % 100)
    }
}

fn main() {
    println!("{}", Dinheiro { centavos: 1250 });
}

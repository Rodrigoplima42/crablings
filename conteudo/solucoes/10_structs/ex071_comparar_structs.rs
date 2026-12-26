// Exercício 71: Mais presentes do derive
//
// O derive cria outras capacidades, separadas por vírgula. As mais comuns:
//
//   Debug      mostrar com {:?}
//   Clone      copiar com .clone()
//   PartialEq  comparar com == e !=

#[derive(Debug, Clone, PartialEq)]
struct Cor {
    vermelho: u8,
    verde: u8,
    azul: u8,
}

fn main() {
    let original = Cor {
        vermelho: 255,
        verde: 120,
        azul: 0,
    };
    let copia = original.clone();
    teste::igual!(original == copia, true);
}

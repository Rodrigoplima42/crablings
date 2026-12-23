// Exercício 100: Desafio final: o estoque
//
// Hora de juntar tudo! Este programa cuida do estoque de uma loja. Cada pedido
// é um texto como "entra café 10" ou "sai café 3".
//
// Complete as três funções marcadas com todo!, uma de cada vez. As regras:
//
//   - um pedido tem três partes; se não tiver, o erro é Incompleto
//   - se a quantidade não for um número, o erro é NaoENumero
//   - se a primeira parte não for "entra" nem "sai", o erro é NaoConheco
//   - se não houver o bastante para sair, o erro é Falta, com quanto falta

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Pedido {
    Entra(String, u32),
    Sai(String, u32),
}

#[derive(Debug, PartialEq)]
enum Erro {
    Incompleto,
    NaoENumero,
    NaoConheco(String),
    Falta(u32),
}

struct Estoque {
    itens: HashMap<String, u32>,
}

fn ler_pedido(texto: &str) -> Result<Pedido, Erro> {
    let partes: Vec<&str> = texto.split_whitespace().collect();
    let [acao, item, quantidade] = partes[..] else {
        return Err(Erro::Incompleto);
    };
    todo!("converta a quantidade e monte o pedido, conforme a ação")
}

impl Estoque {
    fn new() -> Self {
        Self {
            itens: HashMap::new(),
        }
    }

    /// Quanto há de um item. Se ele nunca entrou, é zero.
    fn quanto(&self, item: &str) -> u32 {
        todo!("procure o item no mapa")
    }

    /// Lê o pedido, muda o estoque e devolve quanto sobrou do item.
    fn atender(&mut self, texto: &str) -> Result<u32, Erro> {
        todo!("leia o pedido com ler_pedido e trate os dois casos")
    }
}

fn main() {
    teste::igual!(
        ler_pedido("sai bolo 2"),
        Ok(Pedido::Sai("bolo".to_string(), 2))
    );
    teste::igual!(ler_pedido("sai bolo"), Err(Erro::Incompleto));
    teste::igual!(ler_pedido("sai bolo dois"), Err(Erro::NaoENumero));
    teste::igual!(
        ler_pedido("come bolo 2"),
        Err(Erro::NaoConheco("come".to_string()))
    );

    let mut estoque = Estoque::new();
    teste::igual!(estoque.quanto("café"), 0);
    teste::igual!(estoque.atender("entra café 10"), Ok(10));
    teste::igual!(estoque.atender("entra café 5"), Ok(15));
    teste::igual!(estoque.atender("sai café 12"), Ok(3));
    teste::igual!(estoque.atender("sai café 4"), Err(Erro::Falta(1)));
    teste::igual!(estoque.atender("sai chá 2"), Err(Erro::Falta(2)));
    teste::igual!(estoque.quanto("café"), 3);
}

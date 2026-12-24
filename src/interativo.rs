//! Observa o arquivo do exercício atual, reavalia a cada vez que é salvo e responde às teclas.

use crate::Resposta;
use crate::curso::{Curso, Exercicio};
use crate::executor::{Executor, Resultado, Situacao};
use crate::tela;
use crate::terminal::{Tecla, Terminal, amarelo, apagado, limpar, mostrar_ja, negrito};
use std::time::Duration;
use std::{fs, thread};

const INTERVALO: Duration = Duration::from_millis(200);
const ESTABILIZAR: Duration = Duration::from_millis(40);

pub fn rodar(curso: &mut Curso, executor: &Executor, inicial: usize) -> Resposta<()> {
    let mut modo = Interativo {
        exercicio: curso.exercicios[inicial].clone(),
        curso,
        executor,
        terminal: Terminal::abrir(),
        atual: inicial,
        resultado: None,
        conteudo: Vec::new(),
        dicas_visiveis: 0,
        confirmando_recomeco: false,
        na_teoria: false,
        aviso: String::new(),
    };
    modo.avaliar()?;
    loop {
        match modo.terminal.tecla_ate(INTERVALO) {
            Some(tecla) => {
                if modo.tratar(tecla)? == Seguir::Sair {
                    return Ok(());
                }
            }
            None if modo.arquivo_mudou() => modo.avaliar()?,
            None => {}
        }
    }
}

#[derive(PartialEq)]
enum Seguir {
    Continuar,
    Sair,
}

struct Interativo<'a> {
    curso: &'a mut Curso,
    executor: &'a Executor,
    terminal: Terminal,
    /// A posição do exercício no curso.
    atual: usize,
    exercicio: Exercicio,
    resultado: Option<Resultado>,
    conteudo: Vec<u8>,
    dicas_visiveis: usize,
    confirmando_recomeco: bool,
    na_teoria: bool,
    aviso: String,
}

impl Interativo<'_> {
    fn tratar(&mut self, tecla: Tecla) -> Resposta<Seguir> {
        let letra = match tecla {
            Tecla::Letra(letra) => letra.to_ascii_lowercase(),
            Tecla::Fim => return Ok(Seguir::Sair),
            _ => return Ok(Seguir::Continuar),
        };
        let confirmou = std::mem::take(&mut self.confirmando_recomeco);
        let estava_na_teoria = std::mem::take(&mut self.na_teoria);
        self.aviso.clear();
        match letra {
            'd' => {
                if self.dicas_visiveis == self.exercicio.dicas().len() {
                    self.aviso = "Essas são todas as dicas deste exercício.".to_string();
                } else {
                    self.dicas_visiveis += 1;
                }
                self.desenhar();
            }
            'e' => {
                self.na_teoria = !estava_na_teoria;
                self.desenhar();
            }
            'n' if !self.passou() => {
                self.aviso = "Este ainda não passou. Para deixar para depois, aperte p.".to_string();
                self.desenhar();
            }
            'n' | 'p' => return self.avancar(),
            'l' => self.escolher_no_mapa()?,
            'r' if confirmou => {
                self.curso.recomecar(&self.exercicio)?;
                self.ir_para(self.atual)?;
            }
            'r' => {
                self.confirmando_recomeco = true;
                self.aviso =
                    "Isso apaga o que você escreveu neste exercício. Aperte r de novo para confirmar.".to_string();
                self.desenhar();
            }
            't' => self.confirmar_recomeco_de_tudo()?,
            's' | 'q' => return Ok(Seguir::Sair),
            // A tela continua como está.
            _ => self.na_teoria = estava_na_teoria,
        }
        Ok(Seguir::Continuar)
    }

    fn passou(&self) -> bool {
        self.resultado.as_ref().is_some_and(|r| r.situacao == Situacao::Passou)
    }

    fn avancar(&mut self) -> Resposta<Seguir> {
        let Some(proximo) = self.curso.proximo_pendente(self.atual) else {
            println!();
            tela::fim();
            return Ok(Seguir::Sair);
        };
        self.ir_para(proximo)?;
        Ok(Seguir::Continuar)
    }

    fn ir_para(&mut self, indice: usize) -> Resposta<()> {
        self.atual = indice;
        self.exercicio = self.curso.exercicios[indice].clone();
        self.dicas_visiveis = 0;
        self.avaliar()
    }

    fn avaliar(&mut self) -> Resposta<()> {
        self.aviso.clear();
        self.confirmando_recomeco = false;
        self.na_teoria = false;
        limpar();
        tela::cabecalho(self.curso, &self.exercicio);
        println!("{}", apagado("Compilando..."));
        self.exercicio.garantir_arquivo()?;
        self.conteudo = fs::read(self.exercicio.arquivo())?;
        self.resultado = Some(self.executor.avaliar(&self.exercicio, &self.exercicio.arquivo())?);
        if self.passou() {
            self.curso.marcar_feito(&self.exercicio)?;
        }
        self.desenhar();
        Ok(())
    }

    fn desenhar(&self) {
        limpar();
        tela::cabecalho(self.curso, &self.exercicio);
        if self.na_teoria {
            tela::teoria(&self.exercicio);
        } else if let Some(resultado) = &self.resultado {
            tela::resultado(resultado);
            if self.passou() {
                tela::solucao(&self.exercicio);
            }
            if self.dicas_visiveis > 0 {
                tela::dicas(&self.exercicio, resultado, self.dicas_visiveis);
            }
        }
        if !self.aviso.is_empty() {
            println!("\n{}", amarelo(&self.aviso));
        }
        println!("\n{}", self.botoes());
    }

    /// Em duas linhas, para caber em 80 colunas: as do exercício e as do curso.
    fn botoes(&self) -> String {
        let do_exercicio = [
            ("d", if self.dicas_visiveis > 0 { "mais dica" } else { "dica" }),
            ("e", if self.na_teoria { "voltar" } else { "teoria" }),
            if self.passou() { ("n", "próximo") } else { ("p", "pular") },
        ];
        let do_curso = [("l", "lista"), ("r", "recomeçar"), ("t", "resetar tudo"), ("s", "sair")];
        let botao = |(tecla, nome)| format!("{} {nome}", negrito(format!("[{tecla}]")));
        let linhas = do_exercicio.map(botao).join("  ") + "\n" + &do_curso.map(botao).join("  ");
        if self.terminal.tecla_direta { linhas } else { linhas + &apagado("  (tecla + Enter)") }
    }

    fn escolher_no_mapa(&mut self) -> Resposta<()> {
        limpar();
        tela::mapa(self.curso, &self.exercicio);
        mostrar_ja("Número do exercício + Enter para ir, ou só Enter para voltar: ");

        let digitado = self.digitar(3, |letra| letra.is_ascii_digit());
        if let Ok(numero) = digitado.parse() {
            if let Some(indice) = self.curso.por_numero(numero) {
                return self.ir_para(indice);
            }
            self.aviso = format!("Não existe o exercício {numero}.");
        }
        self.desenhar();
        Ok(())
    }

    /// Pede a palavra inteira, e não só uma tecla, porque apaga o trabalho do curso todo.
    fn confirmar_recomeco_de_tudo(&mut self) -> Resposta<()> {
        limpar();
        tela::mapa(self.curso, &self.exercicio);
        println!("{}", amarelo("Isso apaga o que você escreveu em TODOS os exercícios e volta ao primeiro."));
        println!("{}", amarelo("Não dá para desfazer."));
        mostrar_ja("\nDigite sim + Enter para confirmar, ou só Enter para voltar: ");

        if self.digitar(3, char::is_alphabetic).eq_ignore_ascii_case("sim") {
            self.curso.recomecar_tudo()?;
            return self.ir_para(0);
        }
        self.desenhar();
        Ok(())
    }

    /// O que foi digitado até o Enter, só com as teclas aceitas, ou nada se a pessoa desistiu com Esc.
    fn digitar(&self, limite: usize, aceita: impl Fn(char) -> bool) -> String {
        if !self.terminal.tecla_direta {
            self.terminal.tecla(); // o Enter que veio junto com a tecla do menu
        }
        let mut digitado = String::new();
        loop {
            match self.terminal.tecla() {
                Tecla::Enter => return digitado,
                Tecla::Esc | Tecla::Fim => return String::new(),
                Tecla::Apagar => {
                    if digitado.pop().is_some() {
                        self.terminal.ecoar("\x08 \x08");
                    }
                }
                Tecla::Letra(letra) if digitado.chars().count() < limite && aceita(letra) => {
                    digitado.push(letra);
                    self.terminal.ecoar(&letra.to_string());
                }
                Tecla::Letra(_) => {}
            }
        }
    }

    /// Compara o conteúdo, e não a data, para não reavaliar quando nada mudou de fato.
    fn arquivo_mudou(&self) -> bool {
        // O erro é ignorado de propósito: o arquivo some por um instante quando o editor salva trocando-o.
        let ler = || fs::read(self.exercicio.arquivo()).ok();
        let mut lido = ler();
        if lido.is_none() || lido.as_ref() == Some(&self.conteudo) {
            return false;
        }
        // O editor pode estar no meio da gravação: espera o conteúdo parar de mudar.
        loop {
            thread::sleep(ESTABILIZAR);
            let de_novo = ler();
            if lido.is_some() && lido == de_novo {
                return true;
            }
            lido = de_novo;
        }
    }
}

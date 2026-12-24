//! Cores e leitura de teclas uma a uma, sem esperar o Enter.

use std::io::{IsTerminal, Read, Write};
use std::process::Command;
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
pub enum Tecla {
    Letra(char),
    Enter,
    Esc,
    Apagar,
    /// Não há mais nada para ler.
    Fim,
}

/// Com a entrada redirecionada, cai para o modo linha: a tecla vale depois do Enter.
pub struct Terminal {
    pub tecla_direta: bool,
    teclas: Receiver<Tecla>,
}

impl Terminal {
    /// Quem devolve o terminal como estava é o script que abriu o programa.
    pub fn abrir() -> Terminal {
        let tecla_direta = std::io::stdin().is_terminal()
            && Command::new("stty")
                .args(["-icanon", "-echo", "min", "1", "time", "0"])
                .status()
                .is_ok_and(|s| s.success());
        let (envio, teclas) = channel();
        thread::spawn(move || {
            let mut pedaco = [0; 1024];
            loop {
                let lidos = std::io::stdin().read(&mut pedaco).unwrap_or(0);
                if lidos == 0 {
                    return; // fecha o canal
                }
                // Setas e afins chegam como Esc seguido de outros caracteres, e não valem como comando.
                if lidos > 1 && pedaco[0] == 0x1b {
                    continue;
                }
                for letra in String::from_utf8_lossy(&pedaco[..lidos]).chars() {
                    let tecla = match letra {
                        '\n' | '\r' => Tecla::Enter,
                        '\x1b' => Tecla::Esc,
                        '\x7f' | '\x08' => Tecla::Apagar,
                        _ => Tecla::Letra(letra),
                    };
                    if envio.send(tecla).is_err() {
                        return;
                    }
                }
            }
        });
        Terminal { tecla_direta, teclas }
    }

    pub fn tecla(&self) -> Tecla {
        self.teclas.recv().unwrap_or(Tecla::Fim)
    }

    /// None se nada for apertado nesse tempo.
    pub fn tecla_ate(&self, espera: Duration) -> Option<Tecla> {
        match self.teclas.recv_timeout(espera) {
            Ok(tecla) => Some(tecla),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => Some(Tecla::Fim),
        }
    }

    pub fn ecoar(&self, texto: &str) {
        if self.tecla_direta {
            mostrar_ja(texto);
        }
    }
}

/// Um print que aparece na hora, mesmo sem pular linha.
pub fn mostrar_ja(texto: &str) {
    print!("{texto}");
    let _ = std::io::stdout().flush();
}

static NO_TERMINAL: LazyLock<bool> = LazyLock::new(|| std::io::stdout().is_terminal());
static COM_COR: LazyLock<bool> =
    LazyLock::new(|| *NO_TERMINAL && std::env::var_os("NO_COLOR").is_none_or(|valor| valor.is_empty()));

pub fn limpar() {
    if *NO_TERMINAL {
        print!("\x1b[H\x1b[2J\x1b[3J");
    }
}

fn cor(codigo: u8, texto: impl AsRef<str>) -> String {
    let texto = texto.as_ref();
    if *COM_COR { format!("\x1b[{codigo}m{texto}\x1b[0m") } else { texto.to_string() }
}

pub fn verde(texto: impl AsRef<str>) -> String {
    cor(32, texto)
}

pub fn vermelho(texto: impl AsRef<str>) -> String {
    cor(31, texto)
}

pub fn amarelo(texto: impl AsRef<str>) -> String {
    cor(33, texto)
}

pub fn magenta(texto: impl AsRef<str>) -> String {
    cor(35, texto)
}

pub fn ciano(texto: impl AsRef<str>) -> String {
    cor(36, texto)
}

pub fn negrito(texto: impl AsRef<str>) -> String {
    cor(1, texto)
}

pub fn apagado(texto: impl AsRef<str>) -> String {
    cor(2, texto)
}

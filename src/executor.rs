//! Compila os exercícios e os roda em outro processo, para que nada neles derrube o crablings.

use crate::Resposta;
use crate::curso::Exercicio;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use std::{fs, thread};

const LIMITE: Duration = Duration::from_secs(5);
const LIMITE_SAIDA: usize = 50_000; // bytes

/// Memória em KB e tempo de processador em segundos. O segundo só serve para o caso de o crablings ser
/// morto e deixar para trás um exercício que não termina.
const COM_LIMITES: &str = "ulimit -c 0; ulimit -v 1500000; ulimit -t 20; exec \"$0\"";

/// Avisos que aqui reprovam, porque quase sempre são um engano. Os outros são ignorados.
const REPROVAM: [&str; 5] =
    ["unused_must_use", "unconditional_recursion", "unreachable_code", "unused_comparisons", "unreachable_patterns"];

#[derive(Clone, Copy, PartialEq)]
pub enum Situacao {
    Passou,
    NaoCompila,
    /// Uma verificação do pacote teste não bateu.
    Falhou,
    /// Um panic derrubou o programa.
    Caiu,
    SaidaDiferente,
    /// Estourou o tempo ou imprimiu sem parar.
    NaoTermina,
}

pub struct Resultado {
    pub situacao: Situacao,
    /// Do compilador ou, em Caiu, só o que derrubou o programa.
    pub erros: Vec<Erro>,
    pub saida: String,
    pub esperada: String,
}

/// Um problema em um ponto do exercício. A linha é 0 quando não é de nenhuma específica.
pub struct Erro {
    /// Algo como "E0382", ou vazio se o erro não tem código.
    pub codigo: String,
    pub mensagem: String,
    pub linha: usize,
    pub coluna: usize,
    pub trecho: String,
}

pub struct Executor {
    raiz: PathBuf,
    temporario: PathBuf,
    contador: AtomicUsize,
}

impl Executor {
    pub fn novo(raiz: &Path, temporario: &Path) -> Executor {
        Executor { raiz: raiz.to_path_buf(), temporario: temporario.to_path_buf(), contador: AtomicUsize::new(0) }
    }

    /// Compila e roda a fonte, que é o arquivo do aluno, o original ou a solução do exercício.
    pub fn avaliar(&self, exercicio: &Exercicio, fonte: &Path) -> Resposta<Resultado> {
        let pasta = self.temporario.join(self.contador.fetch_add(1, Ordering::Relaxed).to_string());
        fs::create_dir(&pasta)?;
        let programa = pasta.join("programa");
        let resultado = match self.compilar(fonte, &programa)? {
            erros if erros.is_empty() => rodar(exercicio, fonte, &programa, &pasta),
            erros => {
                Ok(Resultado { situacao: Situacao::NaoCompila, erros, saida: String::new(), esperada: String::new() })
            }
        };
        fs::remove_dir_all(&pasta)?;
        resultado
    }

    fn compilar(&self, fonte: &Path, programa: &Path) -> Resposta<Vec<Erro>> {
        let mut comando = Command::new("rustc");
        comando.args(["--edition", "2024", "--crate-name", "exercicio", "--error-format=short", "--color=never"]);
        comando.args(["-C", "debuginfo=0", "-A", "warnings"]);
        comando.args(REPROVAM.iter().flat_map(|aviso| ["-D", aviso]));
        comando.arg("--extern").arg(format!("teste={}", self.raiz.join(".cache/libteste.rlib").display()));
        let saida = comando.arg(fonte).arg("-o").arg(programa).env_remove("RUSTFLAGS").output()?;
        if saida.status.success() {
            return Ok(Vec::new());
        }
        let mensagens = String::from_utf8_lossy(&saida.stderr);
        let codigo = String::from_utf8_lossy(&fs::read(fonte)?).into_owned();
        let mut erros = ler_erros(&mensagens, &fonte.display().to_string(), &codigo);
        if erros.is_empty() {
            erros.push(erro_em(&codigo, 0, 0, "", mensagens.trim()));
        }
        Ok(erros)
    }
}

/// Cada erro vem em uma linha: /.../ex001_ola_mundo.rs:12:5: error[E0382]: mensagem
fn ler_erros(mensagens: &str, fonte: &str, codigo: &str) -> Vec<Erro> {
    let mut erros: Vec<Erro> = Vec::new();
    for linha in mensagens.lines() {
        let (local, resto) = match linha.strip_prefix(fonte).and_then(|l| l.strip_prefix(':')) {
            Some(l) => l.split_once(": ").unwrap_or((l, "")),
            None => ("", linha),
        };
        if let Some(resto) = resto.strip_prefix("error") {
            let (tipo, mensagem) = resto.split_once(": ").unwrap_or((resto, ""));
            if mensagem.starts_with("aborting due to") {
                continue;
            }
            let mut numeros = local.split(':').map(|n| n.parse().unwrap_or(0));
            let (l, c) = (numeros.next().unwrap_or(0), numeros.next().unwrap_or(0));
            // O fim da mensagem às vezes só repete o começo.
            let mensagem = match mensagem.rsplit_once(": ") {
                Some((comeco, fim)) if comeco.contains(fim) || fim == "not found in this scope" => comeco,
                _ => mensagem,
            };
            erros.push(erro_em(codigo, l, c, tipo.trim_matches(['[', ']']), mensagem));
        } else if let Some(ultimo) = erros.last_mut().filter(|_| local.is_empty() && !linha.trim().is_empty()) {
            // Continuação da mensagem anterior.
            if !["warning", "note", "help", "For more", "Some errors"].iter().any(|p| linha.starts_with(p)) {
                ultimo.mensagem += &format!("\n    {}", linha.trim());
            }
        }
    }
    erros
}

fn erro_em(codigo_fonte: &str, linha: usize, coluna: usize, codigo: &str, mensagem: &str) -> Erro {
    let trecho = linha.checked_sub(1).and_then(|i| codigo_fonte.lines().nth(i));
    Erro {
        codigo: codigo.to_string(),
        mensagem: mensagem.to_string(),
        linha: if trecho.is_some() { linha } else { 0 },
        coluna,
        trecho: trecho.unwrap_or_default().to_string(),
    }
}

fn rodar(exercicio: &Exercicio, fonte: &Path, programa: &Path, pasta: &Path) -> Resposta<Resultado> {
    let mut processo = Command::new("sh")
        .args(["-c", COM_LIMITES])
        .arg(programa)
        .current_dir(pasta)
        .env("RUST_BACKTRACE", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let saida = ler_em_paralelo(processo.stdout.take().unwrap());
    let erros = ler_em_paralelo(processo.stderr.take().unwrap());
    // Se o programa terminar sem ler o que tinha para ler, isto falha, e tudo bem.
    let _ = processo.stdin.take().unwrap().write_all(exercicio.entrada().as_bytes());

    let terminou = esperar(&mut processo)?;
    let (saida, encheu_saida) = saida.join().unwrap();
    let (erros, encheu_erros) = erros.join().unwrap();
    let resultado = |situacao, saida: &str| Resultado {
        situacao,
        erros: Vec::new(),
        saida: normalizar(saida),
        esperada: String::new(),
    };
    if encheu_saida || encheu_erros {
        return Ok(resultado(Situacao::NaoTermina, &(saida + &erros)));
    }
    let Some(certo) = terminou else {
        return Ok(resultado(Situacao::NaoTermina, &(saida + &erros)));
    };
    let codigo = String::from_utf8_lossy(&fs::read(fonte)?).into_owned();
    if let Some((antes, queda)) = ler_queda(&erros, &fonte.display().to_string(), &codigo) {
        return Ok(Resultado { erros: vec![queda], ..resultado(Situacao::Caiu, &(saida + antes)) });
    }
    let obtida = saida + &erros;
    if !certo {
        return Ok(resultado(Situacao::Falhou, &obtida));
    }
    match exercicio.saida_esperada().map(|esperada| normalizar(&esperada)) {
        Some(esperada) if esperada != normalizar(&obtida) => {
            Ok(Resultado { esperada, ..resultado(Situacao::SaidaDiferente, &obtida) })
        }
        _ => Ok(resultado(Situacao::Passou, &obtida)),
    }
}

/// Se terminou a tempo, diz se foi sem erro. Se não, encerra o processo.
fn esperar(processo: &mut Child) -> Resposta<Option<bool>> {
    let inicio = Instant::now();
    while inicio.elapsed() < LIMITE {
        if let Some(fim) = processo.try_wait()? {
            return Ok(Some(fim.success()));
        }
        thread::sleep(Duration::from_millis(5));
    }
    processo.kill()?;
    processo.wait()?;
    Ok(None)
}

/// Para de ler ao passar do limite. Com o cano fechado, o programa que imprime sem parar cai sozinho.
fn ler_em_paralelo(origem: impl Read + Send + 'static) -> thread::JoinHandle<(String, bool)> {
    thread::spawn(move || {
        let mut lido = Vec::new();
        let _ = origem.take(LIMITE_SAIDA as u64 + 1).read_to_end(&mut lido);
        (String::from_utf8_lossy(&lido).into_owned(), lido.len() > LIMITE_SAIDA)
    })
}

/// Procura a mensagem de um panic no que o programa escreveu em stderr, e separa dela o que o próprio
/// programa tinha escrito antes.
fn ler_queda<'a>(erros: &'a str, fonte: &str, codigo: &str) -> Option<(&'a str, Erro)> {
    if let Some(onde) = erros.find("has overflowed its stack") {
        let inicio = erros[..onde].rfind("\nthread ").unwrap_or(0);
        return Some((&erros[..inicio], erro_em(codigo, 0, 0, "", "stack overflow")));
    }
    if let Some(onde) = erros.find("memory allocation of ") {
        let mensagem = erros[onde..].lines().next().unwrap_or_default();
        return Some((&erros[..onde], erro_em(codigo, 0, 0, "", mensagem)));
    }
    // thread 'main' (123) panicked at /.../ex001_ola_mundo.rs:12:5:
    // a mensagem, em uma ou mais linhas
    // note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    let onde = erros.find(" panicked at ")?;
    let inicio = erros[..onde].rfind("thread '").unwrap_or(0);
    let (local, resto) = erros[onde + " panicked at ".len()..].split_once('\n')?;
    let mensagem = resto.split("\nnote: run with").next()?.split("\n\nthread '").next()?;
    let linha = local.strip_prefix(fonte).and_then(|l| l.split(':').nth(1)).and_then(|n| n.parse().ok());
    Some((&erros[..inicio], erro_em(codigo, linha.unwrap_or(0), 0, "", &format!("panic: {}", mensagem.trim()))))
}

/// Ignora espaços no fim das linhas e linhas em branco no fim do texto.
fn normalizar(texto: &str) -> String {
    texto.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim_end().to_string()
}

//! Colore os exemplos de código da teoria, como um editor faria.

use crate::terminal::{amarelo, ciano, magenta, verde};

const PALAVRAS: [&str; 36] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "false", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static",
    "struct", "super", "trait", "true", "type", "use", "where", "while",
];

const TIPOS: [&str; 17] = [
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
    "f32", "f64",
];

pub fn colorir(linha: &str) -> String {
    let mut colorida = String::new();
    let mut resto = linha;
    while !resto.is_empty() {
        let (tamanho, cor) = proxima_parte(resto);
        let (parte, depois) = resto.split_at(tamanho);
        colorida += &cor(parte);
        resto = depois;
    }
    colorida
}

/// Quantos bytes tem a parte que começa o código, e a cor dela.
fn proxima_parte<'a>(codigo: &'a str) -> (usize, fn(&'a str) -> String) {
    if codigo.starts_with("//") {
        return (codigo.len(), verde);
    }
    if codigo.starts_with("/*") {
        return (ate(codigo, "*/"), verde);
    }
    if codigo.starts_with("#[") {
        return (ate(codigo, "]"), ciano);
    }
    if codigo.starts_with('"') {
        return (fim_do_texto(codigo), amarelo);
    }
    if let Some(depois) = codigo.strip_prefix('\'') {
        // 'a' é uma letra, e 'a sozinho é um tempo de vida.
        let letra = depois.starts_with('\\') || depois.chars().nth(1) == Some('\'');
        return if letra { (fim_do_texto(codigo), amarelo) } else { (1 + nome(depois), ciano) };
    }
    let tamanho = nome(codigo);
    let (palavra, depois) = codigo.split_at(tamanho);
    if palavra.starts_with(|c: char| c.is_ascii_digit()) {
        // O ponto só é do número se vier outro algarismo: em 0..5 e em 7.pow(2), não é.
        let casas = depois.strip_prefix('.').filter(|casas| casas.starts_with(|c: char| c.is_ascii_digit()));
        return (tamanho + casas.map_or(0, |casas| 1 + nome(casas)), amarelo);
    }
    if PALAVRAS.contains(&palavra) {
        return (tamanho, magenta);
    }
    if tamanho > 0 && depois.starts_with('!') && !depois.starts_with("!=") {
        return (tamanho + 1, ciano); // uma macro, com a exclamação
    }
    if TIPOS.contains(&palavra) || palavra.starts_with(char::is_uppercase) {
        return (tamanho, ciano);
    }
    (if tamanho > 0 { tamanho } else { codigo.chars().next().map_or(0, char::len_utf8) }, String::from)
}

/// O tamanho da palavra ou do número que começa o código, ou 0.
fn nome(codigo: &str) -> usize {
    codigo.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(codigo.len())
}

fn ate(codigo: &str, fim: &str) -> usize {
    codigo.find(fim).map_or(codigo.len(), |inicio| inicio + fim.len())
}

/// Até a aspa igual à que abriu, sem contar as que vêm depois de uma barra invertida.
fn fim_do_texto(codigo: &str) -> usize {
    let aspa = codigo.chars().next();
    let mut escapada = false;
    for (i, c) in codigo.char_indices().skip(1) {
        if !escapada && Some(c) == aspa {
            return i + c.len_utf8();
        }
        escapada = c == '\\' && !escapada;
    }
    codigo.len()
}

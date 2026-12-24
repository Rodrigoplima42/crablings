//! Os exercícios, na ordem do curso, e o progresso do aluno.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// O original, a solução, as dicas e a teoria ficam em conteudo/ e nunca mudam; o aluno edita a cópia
/// que está em exercicios/.
#[derive(Clone, PartialEq)]
pub struct Exercicio {
    raiz: PathBuf,
    /// 06_funcoes
    pub topico: String,
    /// ex040_argumentos
    pub nome: String,
    pub numero: usize,
    pub titulo: String,
    fonte: String,
}

impl Exercicio {
    fn ler(raiz: &Path, topico: &str, nome: &str) -> io::Result<Exercicio> {
        let mut exercicio = Exercicio {
            raiz: raiz.to_path_buf(),
            topico: topico.to_string(),
            nome: nome.to_string(),
            numero: nome.get(2..5).and_then(|n| n.parse().ok()).unwrap_or(0),
            titulo: String::new(),
            fonte: String::new(),
        };
        exercicio.fonte = fs::read_to_string(exercicio.original())?;
        // A primeira linha é sempre "// Exercício 40: Título".
        let primeira = exercicio.fonte.lines().next().unwrap_or_default();
        exercicio.titulo = primeira.split_once(':').map_or("", |(_, titulo)| titulo).trim().to_string();
        Ok(exercicio)
    }

    fn caminho(&self, pasta: &str, extensao: &str) -> PathBuf {
        self.raiz.join(pasta).join(&self.topico).join(format!("{}.{extensao}", self.nome))
    }

    pub fn arquivo(&self) -> PathBuf {
        self.caminho("exercicios", "rs")
    }

    pub fn original(&self) -> PathBuf {
        self.caminho("conteudo/originais", "rs")
    }

    pub fn solucao(&self) -> PathBuf {
        self.caminho("conteudo/solucoes", "rs")
    }

    /// Da mais leve para a mais direta. No arquivo, são separadas por uma linha com "~".
    pub fn dicas(&self) -> Vec<String> {
        let texto = fs::read_to_string(self.caminho("conteudo/dicas", "txt")).unwrap_or_default();
        texto.trim().split("\n~\n").filter(|dica| !dica.is_empty()).map(String::from).collect()
    }

    /// O que está por trás do exercício. A primeira linha é o título. Vazio se não houver.
    pub fn teoria(&self) -> String {
        fs::read_to_string(self.caminho("conteudo/teoria", "txt")).unwrap_or_default()
    }

    /// O que o programa recebe como se fosse digitado.
    pub fn entrada(&self) -> String {
        self.bloco("// Entrada do programa:").unwrap_or_default()
    }

    /// Fica nos comentários do cabeçalho, para o aluno também poder ver.
    pub fn saida_esperada(&self) -> Option<String> {
        self.bloco("// Saída esperada:")
    }

    fn bloco(&self, marca: &str) -> Option<String> {
        let mut linhas = self.fonte.lines();
        linhas.find(|linha| *linha == marca)?;
        Some(linhas.map_while(|linha| linha.strip_prefix("//   ")).map(|linha| format!("{linha}\n")).collect())
    }

    pub fn voltar_ao_original(&self) -> io::Result<()> {
        fs::create_dir_all(self.raiz.join("exercicios").join(&self.topico))?;
        fs::write(self.arquivo(), &self.fonte)
    }

    pub fn garantir_arquivo(&self) -> io::Result<()> {
        if self.arquivo().exists() { Ok(()) } else { self.voltar_ao_original() }
    }
}

pub struct Curso {
    pub exercicios: Vec<Exercicio>,
    progresso: PathBuf,
    feitos: BTreeSet<String>,
}

impl Curso {
    pub fn abrir(raiz: &Path) -> io::Result<Curso> {
        let originais = raiz.join("conteudo/originais");
        let mut exercicios = Vec::new();
        for topico in nomes(&originais)? {
            for arquivo in nomes(&originais.join(&topico))? {
                if let Some(nome) = arquivo.strip_suffix(".rs") {
                    exercicios.push(Exercicio::ler(raiz, &topico, nome)?);
                }
            }
        }
        let progresso = raiz.join(".progresso");
        let salvo = if progresso.exists() { fs::read_to_string(&progresso)? } else { String::new() };
        let feitos = salvo.split_whitespace().map(String::from).collect();
        Ok(Curso { exercicios, progresso, feitos })
    }

    pub fn feito(&self, exercicio: &Exercicio) -> bool {
        self.feitos.contains(&exercicio.nome)
    }

    pub fn total_feitos(&self) -> usize {
        self.exercicios.iter().filter(|e| self.feito(e)).count()
    }

    pub fn por_topico(&self) -> impl Iterator<Item = &[Exercicio]> {
        self.exercicios.chunk_by(|a, b| a.topico == b.topico)
    }

    pub fn por_numero(&self, numero: usize) -> Option<usize> {
        self.exercicios.iter().position(|e| e.numero == numero)
    }

    pub fn primeiro_pendente(&self) -> Option<usize> {
        self.exercicios.iter().position(|e| !self.feito(e))
    }

    /// O próximo depois do atual; se não houver, volta aos que foram pulados.
    pub fn proximo_pendente(&self, atual: usize) -> Option<usize> {
        let depois = (atual + 1..self.exercicios.len()).find(|&i| !self.feito(&self.exercicios[i]));
        depois.or_else(|| self.primeiro_pendente())
    }

    /// Cria em exercicios/ as cópias que ainda não existem, sem tocar nas que o aluno já editou.
    pub fn preparar_exercicios(&self) -> io::Result<()> {
        self.exercicios.iter().try_for_each(Exercicio::garantir_arquivo)
    }

    pub fn marcar_feito(&mut self, exercicio: &Exercicio) -> io::Result<()> {
        if self.feitos.insert(exercicio.nome.clone()) { self.salvar() } else { Ok(()) }
    }

    pub fn recomecar(&mut self, exercicio: &Exercicio) -> io::Result<()> {
        exercicio.voltar_ao_original()?;
        self.feitos.remove(&exercicio.nome);
        self.salvar()
    }

    pub fn recomecar_tudo(&mut self) -> io::Result<()> {
        self.exercicios.iter().try_for_each(Exercicio::voltar_ao_original)?;
        self.feitos.clear();
        self.salvar()
    }

    fn salvar(&self) -> io::Result<()> {
        fs::write(&self.progresso, self.feitos.iter().map(|nome| format!("{nome}\n")).collect::<String>())
    }
}

/// O que há em uma pasta, em ordem alfabética, que é a ordem do curso.
fn nomes(pasta: &Path) -> io::Result<BTreeSet<String>> {
    fs::read_dir(pasta)?.map(|item| Ok(item?.file_name().to_string_lossy().into_owned())).collect()
}

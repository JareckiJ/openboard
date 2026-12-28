//! The window's text in the system's language: English, or Brazilian Portuguese from `PT_BR`.
//! Commands, stored names, and the core's messages stay English.

use std::fmt::Display;
use std::sync::OnceLock;

use gtk4::glib;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    English,
    Portuguese,
}

static LANG: OnceLock<Lang> = OnceLock::new();

/// Takes the system's language for the whole run; until then text is English.
pub fn init() {
    LANG.get_or_init(|| detect(glib::language_names().iter().map(|name| name.as_str())));
}

pub fn lang() -> Lang {
    #[cfg(test)]
    if let Some(lang) = tests::LANG.get() {
        return lang;
    }
    LANG.get().copied().unwrap_or(Lang::English)
}

/// The first language we have in the user's order of locale names, like `pt_BR.UTF-8`.
fn detect<'a>(names: impl IntoIterator<Item = &'a str>) -> Lang {
    names
        .into_iter()
        .find_map(|name| match name.split(['_', '.', '@']).next() {
            Some("pt") => Some(Lang::Portuguese),
            Some("en" | "C") => Some(Lang::English),
            _ => None,
        })
        .unwrap_or(Lang::English)
}

/// The text in the current language: `tr!("Cancel")`, or `tr!("Move to {0}", name)` with values.
/// `tr!("Reset" as "status")` reads the entry `Reset|status`, for English that needs two translations.
/// Text without an entry in `PT_BR` doesn't compile, nor does a wrong number of values.
macro_rules! tr {
    ($text:literal) => {
        $crate::l10n::pick($text, const { $crate::l10n::index($text, 0) })
    };
    ($text:literal as $context:literal) => {
        $crate::l10n::pick($text, const { $crate::l10n::index(concat!($text, "|", $context), 0) })
    };
    ($text:literal, $($value:expr),+) => {
        $crate::l10n::fill(
            $crate::l10n::pick($text, const { $crate::l10n::index($text, [$(stringify!($value)),+].len()) }),
            &[$(&$value),+],
        )
    };
}
pub(crate) use tr;

/// A count with its noun: `plural!(count, "{0} project", "{0} projects")`.
macro_rules! plural {
    ($count:expr, $one:literal, $other:literal) => {
        if $crate::l10n::is_one($count as usize) {
            $crate::l10n::tr!($one, $count)
        } else {
            $crate::l10n::tr!($other, $count)
        }
    };
}
pub(crate) use plural;

/// Whether a count takes the singular: 1 in English, 0 and 1 in Portuguese.
pub fn is_one(count: usize) -> bool {
    match lang() {
        Lang::English => count == 1,
        Lang::Portuguese => count <= 1,
    }
}

pub fn pick(english: &'static str, index: usize) -> &'static str {
    match lang() {
        Lang::English => english,
        Lang::Portuguese => PT_BR[index].1,
    }
}

/// Puts `values` in place of `{0}`, `{1}`, and so on. Braces inside a value stay as they are.
pub fn fill(text: &str, values: &[&dyn Display]) -> String {
    let mut parts = text.split('{');
    let mut filled = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (index, rest) = part.split_once('}').expect("a closed placeholder");
        filled += &values[index.parse::<usize>().expect("a numbered placeholder")].to_string();
        filled += rest;
    }
    filled
}

/// The place of `key` in `PT_BR`, looked up while compiling.
pub const fn index(key: &str, values: usize) -> usize {
    let mut at = 0;
    while at < PT_BR.len() {
        if same(PT_BR[at].0, key) {
            assert!(placeholders(key) == values, "the values don't match the text's placeholders");
            return at;
        }
        at += 1;
    }
    panic!("add this text to PT_BR in l10n.rs");
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut at = 0;
    while at < a.len() && at < b.len() && a[at] == b[at] {
        at += 1;
    }
    at == a.len() && at == b.len()
}

const fn placeholders(text: &str) -> usize {
    let (text, mut at, mut count) = (text.as_bytes(), 0, 0);
    while at < text.len() {
        count += (text[at] == b'{') as usize;
        at += 1;
    }
    count
}

const PT_BR: &[(&str, &str)] = &[
    // Shared words
    ("Add", "Adicionar"),
    ("Cancel", "Cancelar"),
    ("Clear", "Limpar"),
    ("Apply", "Aplicar"),
    ("Copy", "Copiar"),
    ("Create", "Criar"),
    ("Delete", "Excluir"),
    ("Delete…", "Excluir…"),
    ("Archive", "Arquivar"),
    ("Import", "Importar"),
    ("Import…", "Importar…"),
    ("Export", "Exportar"),
    ("Name", "Nome"),
    ("None", "Nenhum"),
    ("None|swimlanes", "Nenhuma"),
    ("Open", "Abrir"),
    ("Quit", "Sair"),
    ("Release", "Liberar"),
    ("Remove", "Remover"),
    ("Rename…", "Renomear…"),
    ("Reset", "Redefinir"),
    ("Reset|status", "Redefinido"),
    ("Restore", "Restaurar"),
    ("Retry", "Tentar novamente"),
    ("Save", "Salvar"),
    ("Saved", "Salvo"),
    ("Saving…", "Salvando…"),
    ("Search", "Pesquisar"),
    ("Settings", "Configurações"),
    ("Title", "Título"),
    ("Today", "Hoje"),
    ("Tomorrow", "Amanhã"),
    ("Pin", "Fixar"),
    ("Pin to sidebar", "Fixar na barra lateral"),
    ("Unpin", "Desafixar"),
    ("Move up", "Mover para cima"),
    ("Move down", "Mover para baixo"),
    ("Move left", "Mover para a esquerda"),
    ("Move right", "Mover para a direita"),
    ("Delete “{0}”?", "Excluir “{0}”?"),
    ("This can't be undone.", "Não é possível desfazer esta ação."),
    // Work item properties
    ("Task", "Tarefa"),
    ("Feature", "Funcionalidade"),
    ("Improvement", "Melhoria"),
    ("Bug", "Bug"),
    ("Urgent", "Urgente"),
    ("High", "Alta"),
    ("Medium", "Média"),
    ("Low", "Baixa"),
    ("No priority", "Sem prioridade"),
    ("To Do", "A fazer"),
    ("In Progress", "Em andamento"),
    ("Done", "Concluído"),
    ("Status", "Status"),
    ("Type", "Tipo"),
    ("Priority", "Prioridade"),
    ("Label", "Etiqueta"),
    ("Labels", "Etiquetas"),
    ("Module", "Módulo"),
    ("Modules", "Módulos"),
    ("Due date", "Data de entrega"),
    ("YYYY-MM-DD", "AAAA-MM-DD"),
    ("Notes", "Notas"),
    ("Agent", "Agente"),
    ("Working", "Trabalhando"),
    ("Blocked", "Bloqueado"),
    ("Idle", "Ocioso"),
    // Colors
    ("Indigo", "Índigo"),
    ("Blue", "Azul"),
    ("Teal", "Azul-petróleo"),
    ("Green", "Verde"),
    ("Yellow", "Amarelo"),
    ("Orange", "Laranja"),
    ("Red", "Vermelho"),
    ("Pink", "Rosa"),
    ("Purple", "Roxo"),
    ("Gray", "Cinza"),
    ("Graphite", "Grafite"),
    // Startup and sidebar
    ("Can’t open your data", "Não foi possível abrir seus dados"),
    ("Home", "Início"),
    ("Overview", "Visão geral"),
    ("Work items", "Itens de trabalho"),
    ("Pinned", "Fixados"),
    ("New work item", "Novo item de trabalho"),
    ("New project", "Novo projeto"),
    ("New project (Ctrl Shift N)", "Novo projeto (Ctrl Shift N)"),
    ("Settings (Ctrl ,)", "Configurações (Ctrl ,)"),
    // Pages
    ("Project", "Projeto"),
    ("Projects", "Projetos"),
    ("Change Icon…", "Alterar ícone…"),
    ("Archived", "Arquivados"),
    ("Archived|item", "Arquivado"),
    ("Good morning", "Bom dia"),
    ("Good afternoon", "Boa tarde"),
    ("Good evening", "Boa noite"),
    ("Overdue", "Atrasados"),
    ("Due this week", "Para esta semana"),
    ("In progress", "Em andamento"),
    ("Nothing here.", "Nada por aqui."),
    ("{0} open", "{0} em aberto"),
    ("No projects yet", "Nenhum projeto ainda"),
    (
        "A project holds a board, its modules, and its labels.",
        "Um projeto reúne um quadro, os módulos e as etiquetas dele.",
    ),
    ("Progress", "Progresso"),
    ("{0} open, {1} done, {2} overdue", "Em aberto: {0}, concluídos: {1}, atrasados: {2}"),
    ("Lanes", "Colunas"),
    ("Waiting for an unfinished work item", "Aguardando um item de trabalho não concluído"),
    ("Held by {0}", "Com {0}"),
    ("Held by {0}, blocked", "Com {0}, bloqueado"),
    ("Move to {0}", "Mover para {0}"),
    ("Copy task ID", "Copiar ID da tarefa"),
    ("Release from {0}", "Liberar de {0}"),
    (
        "This can't be undone. Archive keeps it instead.",
        "Não é possível desfazer esta ação. Para manter o item, arquive-o.",
    ),
    ("Lane", "Coluna"),
    ("Rename lane", "Renomear coluna"),
    ("Type: {0}", "Tipo: {0}"),
    ("New lane…", "Nova coluna…"),
    ("New lane", "Nova coluna"),
    ("Delete the lane “{0}”?", "Excluir a coluna “{0}”?"),
    ("Its work items move to the backlog.", "Os itens de trabalho dela serão movidos para o backlog."),
    ("New task", "Nova tarefa"),
    ("Task title", "Título da tarefa"),
    ("Empty", "Vazio"),
    ("No module", "Sem módulo"),
    ("No label", "Sem etiqueta"),
    ("Filters", "Filtros"),
    ("Clear filters", "Limpar filtros"),
    ("Any", "Qualquer"),
    ("Display options", "Opções de exibição"),
    ("Show on cards", "Mostrar nos cartões"),
    ("Backlog column", "Coluna Backlog"),
    ("Swimlanes", "Raias"),
    ("Cards", "Cartões"),
    ("Solid", "Sólido"),
    ("Density", "Densidade"),
    ("Comfortable", "Confortável"),
    ("Compact", "Compacta"),
    ("Done lanes show", "Colunas concluídas mostram"),
    ("Last 7 days", "Últimos 7 dias"),
    ("Last 30 days", "Últimos 30 dias"),
    ("All work items", "Todos os itens de trabalho"),
    ("Show every work item", "Mostrar todos os itens de trabalho"),
    ("List", "Lista"),
    ("Add work item", "Adicionar item de trabalho"),
    ("New work item here", "Novo item de trabalho aqui"),
    ("New module", "Novo módulo"),
    (
        "A module groups work items into a larger piece of work.",
        "Um módulo agrupa itens de trabalho em um trabalho maior.",
    ),
    ("Show work items", "Mostrar itens de trabalho"),
    ("Description…", "Descrição…"),
    ("Delete the module “{0}”?", "Excluir o módulo “{0}”?"),
    ("Its work items stay.", "Os itens de trabalho dele serão mantidos."),
    ("New label", "Nova etiqueta"),
    ("Rename label", "Renomear etiqueta"),
    ("Labels mark work items across the board.", "As etiquetas marcam itens de trabalho em todo o quadro."),
    ("{0} work item", "{0} item de trabalho"),
    ("{0} work items", "{0} itens de trabalho"),
    ("Delete the label “{0}”?", "Excluir a etiqueta “{0}”?"),
    ("Work items lose it.", "Ela será removida dos itens de trabalho."),
    ("No archived work items.", "Nenhum item de trabalho arquivado."),
    // Task panel
    ("Details", "Detalhes"),
    ("History", "Histórico"),
    ("Links", "Vínculos"),
    ("Work item links (Ctrl L)", "Vínculos do item de trabalho (Ctrl L)"),
    ("Close (Esc)", "Fechar (Esc)"),
    ("No labels yet. Add them on the Labels page.", "Nenhuma etiqueta ainda. Adicione na página Etiquetas."),
    ("Choose due date", "Escolher data de entrega"),
    ("Hand it back from {0} so another agent can claim it", "Retirar de {0} para que outro agente possa assumir"),
    ("Copy ID", "Copiar ID"),
    ("Copy URL", "Copiar URL"),
    ("Created  {0}", "Criado em  {0}"),
    ("Attachments", "Anexos"),
    ("Add attachments", "Adicionar anexos"),
    ("Drop files here or click Add.", "Solte arquivos aqui ou clique em Adicionar."),
    ("Missing file · {0}", "Arquivo ausente · {0}"),
    ("Open file", "Abrir arquivo"),
    ("Reveal in file manager", "Mostrar no gerenciador de arquivos"),
    ("File is missing on disk", "O arquivo não está no disco"),
    ("{0} is missing on disk.", "{0} não está no disco."),
    ("Remove attachment", "Remover anexo"),
    ("Remove “{0}”?", "Remover “{0}”?"),
    (
        "This removes the attachment from this work item and deletes OpenBoard's local copy.",
        "Isso remove o anexo deste item de trabalho e exclui a cópia local do OpenBoard.",
    ),
    (
        "The file is already missing on disk. This removes its record from this work item.",
        "O arquivo já não está no disco. Isso remove o registro dele deste item de trabalho.",
    ),
    (
        "Couldn't attach {0}: only local files are supported.",
        "Não foi possível anexar {0}: somente arquivos locais são aceitos.",
    ),
    ("Couldn't open file picker: {0}", "Não foi possível abrir o seletor de arquivos: {0}"),
    ("Couldn't open {0}: {1}", "Não foi possível abrir {0}: {1}"),
    ("Couldn't reveal {0}: {1}", "Não foi possível mostrar {0}: {1}"),
    ("Couldn't load attachments: {0}", "Não foi possível carregar os anexos: {0}"),
    // History
    ("Created", "Criado"),
    ("Restored", "Restaurado"),
    ("Deleted", "Excluído"),
    ("Number", "Número"),
    ("blocks", "bloqueia"),
    ("relates", "relacionado a"),
    ("evidence", "evidência"),
    ("Cycle", "Ciclo"),
    ("Commit ID", "ID do commit"),
    ("Commit date", "Data do commit"),
    ("Outside link", "Vínculo externo"),
    ("{0} removed", "Removido: {0}"),
    ("synced", "sincronizado"),
    ("not applied (a newer edit won)", "não aplicado (uma edição mais recente prevaleceu)"),
    ("refused", "recusado"),
    ("renumbered", "renumerado"),
    // Notes editor
    ("Copy code", "Copiar código"),
    ("Copy the code block at the cursor (Ctrl+Shift+C)", "Copiar o bloco de código no cursor (Ctrl+Shift+C)"),
    ("Ctrl+click a link to open it", "Ctrl+clique em um link para abrir"),
    // Project form and menu
    ("Create a project first.", "Crie um projeto primeiro."),
    ("Project settings", "Configurações do projeto"),
    ("Project Settings…", "Configurações do projeto…"),
    ("From the name, like WEB", "A partir do nome, como WEB"),
    ("Key", "Chave"),
    ("Look", "Visual"),
    ("Edit Theme…", "Editar tema…"),
    ("Archived work items", "Itens de trabalho arquivados"),
    ("Export project…", "Exportar projeto…"),
    ("Archive project", "Arquivar projeto"),
    ("Delete project…", "Excluir projeto…"),
    (
        "The project and all of its work items are deleted. This can't be undone.",
        "O projeto e todos os itens de trabalho dele serão excluídos. Não é possível desfazer esta ação.",
    ),
    // Settings
    ("Appearance", "Aparência"),
    ("System", "Sistema"),
    ("Light", "Claro"),
    ("Dark", "Escuro"),
    ("Accent", "Destaque"),
    ("Use the desktop's accent color", "Usar a cor de destaque do sistema"),
    ("App icon", "Ícone do aplicativo"),
    (
        "Launchers may show the new icon only after you log in again.",
        "Os menus de aplicativos podem mostrar o novo ícone só depois que você entrar novamente na sessão.",
    ),
    ("Data", "Dados"),
    ("Export everything…", "Exportar tudo…"),
    ("Manage…", "Gerenciar…"),
    ("Data folder", "Pasta de dados"),
    ("Backups folder", "Pasta de backups"),
    ("Folder unavailable", "Pasta indisponível"),
    ("Couldn’t open folder", "Não foi possível abrir a pasta"),
    (
        "A JSON backup is written to Backups beside it once a day.",
        "Um backup em JSON é salvo uma vez por dia na pasta Backups, ao lado dele.",
    ),
    ("Include attachments in backups", "Incluir anexos nos backups"),
    (
        "Also copies your attached files to the Backups folder, so importing a backup brings back files you deleted. \
         The copy of a deleted file is kept until the last backup that includes it is removed.",
        "Também copia os arquivos anexados para a pasta Backups; assim, importar um backup traz de volta os arquivos \
         que você excluiu. A cópia de um arquivo excluído é mantida até que o último backup que a inclui seja removido.",
    ),
    ("Archived projects", "Projetos arquivados"),
    // Export and import
    ("Couldn't write {0}: {1}", "Não foi possível gravar {0}: {1}"),
    ("Couldn't read {0}: {1}", "Não foi possível ler {0}: {1}"),
    ("Import this file?", "Importar este arquivo?"),
    (
        "Merge adds its items and overwrites items with the same id. Replace deletes everything here first.",
        "Mesclar adiciona os itens do arquivo e substitui os que têm o mesmo ID. Substituir tudo exclui primeiro todos \
         os dados atuais.",
    ),
    ("Merge", "Mesclar"),
    ("Replace everything", "Substituir tudo"),
    (
        "Couldn't write a backup first, so nothing was replaced.",
        "Não foi possível gravar um backup antes, então nada foi substituído.",
    ),
    ("Imported {0} and {1}.", "Itens importados: {0} e {1}."),
    ("{0} project", "{0} projeto"),
    ("{0} projects", "{0} projetos"),
    ("Attached files that couldn't be found: {0}.", "Arquivos anexados que não foram encontrados: {0}."),
    ("Some attached files couldn't be brought back: {0}", "Não foi possível recuperar alguns arquivos anexados: {0}"),
    // Ctrl K
    ("Search work items, projects, and commands", "Pesquise itens de trabalho, projetos e comandos"),
    ("Go to Home", "Ir para o Início"),
    ("Show as Kanban", "Mostrar como Kanban"),
    ("Show as List", "Mostrar como Lista"),
    ("Hide or show the sidebar", "Ocultar ou mostrar a barra lateral"),
    ("Configure connectors…", "Configurar conectores…"),
    // Work item links
    ("Work item links", "Vínculos do item de trabalho"),
    ("Blocks", "Bloqueia"),
    ("Blocked by", "Bloqueado por"),
    ("Relates to", "Relacionado a"),
    ("Evidence", "Evidência"),
    ("Task ID, e.g. WEB-12", "ID da tarefa, ex.: WEB-12"),
    ("URL or file path", "URL ou caminho do arquivo"),
    ("Add link", "Adicionar vínculo"),
    ("No links yet.", "Nenhum vínculo ainda."),
    ("Open work item", "Abrir item de trabalho"),
    ("Unlink", "Desvincular"),
    ("Select a work item first.", "Selecione um item de trabalho primeiro."),
    ("Select a relation.", "Selecione uma relação."),
    ("Enter a task ID such as WEB-12.", "Informe um ID de tarefa, como WEB-12."),
    ("Project not found.", "Projeto não encontrado."),
    ("Work item not found.", "Item de trabalho não encontrado."),
    ("Linked task no longer exists.", "A tarefa vinculada não existe mais."),
    // Connectors
    ("Connectors", "Conectores"),
    (
        "No connectors installed. Add one with openboard connector add FOLDER.",
        "Nenhum conector instalado. Adicione um com openboard connector add FOLDER.",
    ),
    ("Enabled", "Ativado"),
    ("Disabled", "Desativado"),
    ("Needs {0}", "Falta configurar: {0}"),
    ("Run now", "Executar agora"),
    ("Running…", "Executando…"),
    ("Completed", "Concluído"),
    ("Run failed. Check the connector log.", "A execução falhou. Verifique o log do conector."),
    ("Cannot locate OpenBoard.", "Não foi possível localizar o OpenBoard."),
    ("Configure connectors", "Configurar conectores"),
    (
        "No connectors installed. Use openboard connector add FOLDER to install one.",
        "Nenhum conector instalado. Use openboard connector add FOLDER para instalar um.",
    ),
    ("No global settings", "Nenhuma configuração global"),
    ("Use the CLI for per-project settings.", "Use a linha de comando para as configurações de cada projeto."),
    ("{0} (required)", "{0} (obrigatório)"),
    ("Configure this field with the CLI.", "Configure este campo pela linha de comando."),
    ("A value is required.", "Informe um valor."),
    ("This value does not match the required format.", "Este valor não corresponde ao formato exigido."),
    ("Enter secret", "Informe o segredo"),
    ("Saved · enter a replacement", "Salvo · informe um novo valor"),
    ("Connector settings changed. Reopen this window.", "As configurações do conector mudaram. Reabra esta janela."),
    ("Saved in the owner-only fallback file.", "Salvo no arquivo alternativo, que só o seu usuário pode ler."),
    ("Could not save the setting.", "Não foi possível salvar a configuração."),
    ("Remove the saved value for {0}?", "Remover o valor salvo de {0}?"),
    // Icon picker
    ("Smileys & People", "Rostos e pessoas"),
    ("Animals & Nature", "Animais e natureza"),
    ("Food & Drink", "Comidas e bebidas"),
    ("Activity", "Atividades"),
    ("Travel & Places", "Viagens e lugares"),
    ("Objects", "Objetos"),
    ("Symbols", "Símbolos"),
    ("Flags", "Bandeiras"),
    ("Icon", "Ícone"),
    ("Remove the icon", "Remover o ícone"),
    // Theme editor
    ("Follow the system", "Seguir o sistema"),
    ("Light sidebar", "Barra lateral clara"),
    ("Dark sidebar", "Barra lateral escura"),
    ("Remove the selected color", "Remover a cor selecionada"),
    ("Add a color (up to three)", "Adicionar uma cor (até três)"),
    (
        "How strong the theme is: faint on the left, solid on the right",
        "Intensidade do tema: suave à esquerda, forte à direita",
    ),
    ("Grain", "Granulação"),
    ("Previous colors", "Cores anteriores"),
    ("More colors", "Mais cores"),
    ("No color", "Sem cor"),
    ("Vivid", "Vivas"),
    ("Pastel", "Pastel"),
    ("Neutral", "Neutras"),
];

#[cfg(test)]
pub mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// The language of one test, so tests in other threads keep theirs.
        pub(super) static LANG: Cell<Option<Lang>> = const { Cell::new(None) };
    }

    pub fn in_portuguese<T>(f: impl FnOnce() -> T) -> T {
        LANG.set(Some(Lang::Portuguese));
        let shown = f();
        LANG.set(None);
        shown
    }

    #[test]
    fn the_first_supported_language_wins() {
        let of = |names: &[&str]| detect(names.iter().copied());
        assert_eq!(of(&["pt_BR.UTF-8", "pt_BR", "pt", "C"]), Lang::Portuguese);
        assert_eq!(of(&["pt_PT@euro", "C"]), Lang::Portuguese);
        assert_eq!(of(&["fr_FR", "fr", "pt_BR", "en", "C"]), Lang::Portuguese);
        assert_eq!(of(&["en_US.UTF-8", "en", "pt_BR", "C"]), Lang::English);
        assert_eq!(of(&["C", "pt"]), Lang::English);
        assert_eq!(of(&["de_DE", "ptx"]), Lang::English);
        assert_eq!(of(&[]), Lang::English);
    }

    #[test]
    fn text_follows_the_language_and_its_context() {
        assert_eq!(tr!("Cancel"), "Cancel");
        assert_eq!(tr!("Reset" as "status"), "Reset");
        assert_eq!(in_portuguese(|| tr!("Cancel")), "Cancelar");
        assert_eq!(in_portuguese(|| (tr!("Reset"), tr!("Reset" as "status"))), ("Redefinir", "Redefinido"));
    }

    #[test]
    fn fill_replaces_each_placeholder_once() {
        assert_eq!(fill("{1} of {0}", &[&"{1}", &2]), "2 of {1}");
        assert_eq!(fill("plain", &[]), "plain");
        assert_eq!(in_portuguese(|| tr!("Delete “{0}”?", "a {0} b")), "Excluir “a {0} b”?");
    }

    #[test]
    fn counts_pick_the_form_of_each_language() {
        let shown = |count: u32| plural!(count, "{0} work item", "{0} work items");
        assert_eq!([0, 1, 2].map(shown), ["0 work items", "1 work item", "2 work items"]);
        assert_eq!(
            in_portuguese(|| [0, 1, 2].map(shown)),
            ["0 item de trabalho", "1 item de trabalho", "2 itens de trabalho"]
        );
    }

    /// `fill` counts on the same placeholders, and menus trim or keep a closing "…" in every language.
    #[test]
    fn every_translation_keeps_placeholders_and_ellipsis() {
        for (at, (key, portuguese)) in PT_BR.iter().enumerate() {
            let english = key.split('|').next().unwrap();
            let holes = |text: &str| {
                let mut found: Vec<char> = text.split('{').skip(1).filter_map(|part| part.chars().next()).collect();
                found.sort();
                found
            };
            assert_eq!(holes(english), holes(portuguese), "{key}");
            assert_eq!(english.ends_with('…'), portuguese.ends_with('…'), "{key}");
            assert!(!portuguese.is_empty(), "{key}");
            assert!(PT_BR[..at].iter().all(|(other, _)| other != key), "{key} is there twice");
        }
    }
}

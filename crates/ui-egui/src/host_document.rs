//! A host that owns the document (storytold/wordcraft#9127): the page that frames WordCraft
//! (`?host=parent` with `&file=minimal` on the web) sends the one document to edit and keeps what
//! is saved, so the window edits that document and nothing else. There is no Start screen and no recovery prompt;
//! File keeps the document's own pages (Info, Save, Save As, Print, Export, Options); New, Open,
//! Close and New Window are greyed in every surface and refused when run; and a document dropped
//! on the window is refused, while pictures, fonts and recipient lists still go in. The host's
//! document arrives as bytes and opens in place of the blank one ([`crate::WordApp::open_file`]).

use serde_json::Value;

/// Whether the File side menu keeps page `page` for a host-owned document. "save" is a row that
/// runs Save, not a page that shows.
pub(crate) fn keeps_page(page: &str) -> bool {
    matches!(page, "info" | "save" | "saveAs" | "print" | "export" | "options")
}

/// Whether a host-owned document refuses command `id`: the ones that would replace, add or close a
/// document. `file.open` runs only with the bytes a host delivery carries (`data`), which is how the
/// host's document, and a retry of it with its password, come in; `params` is `None` when only the
/// command's enabled state is asked, which a bare Open (its shortcut, its button) has.
pub(crate) fn refuses(id: &str, params: Option<&Value>) -> bool {
    match id {
        "file.new" | "file.newFromTemplate" | "file.close" | "file.closeDocument" | "file.recover" | "view.newWindow" => true,
        "file.open" => params.is_none_or(|p| p.get("data").is_none()),
        _ => false,
    }
}

/// Why a host-owned document refuses a command or a dropped document, in English: the command
/// states' reason, which their hints translate.
pub(crate) const REFUSAL: &str = "This window edits only the document its host opened.";

/// [`REFUSAL`] in the interface language, for the status line and the open-failure notice.
pub(crate) fn refusal() -> String {
    crate::tl!(REFUSAL).to_owned()
}

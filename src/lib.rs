use zed_extension_api as zed;

const LANGUAGE_SERVER_BINARY: &str = "adonisjs-routes-goto-ls";

struct AdonisJsRoutesGotoExtension;

impl zed::Extension for AdonisJsRoutesGotoExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree.which(LANGUAGE_SERVER_BINARY).ok_or_else(|| {
            format!("Could not find `{LANGUAGE_SERVER_BINARY}` on PATH. Install it before enabling the Zed extension.")
        })?;

        Ok(zed::Command {
            command,
            args: vec!["--stdio".to_string()],
            env: Vec::new(),
        })
    }
}

zed::register_extension!(AdonisJsRoutesGotoExtension);

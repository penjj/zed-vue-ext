use zed::lsp::{Completion, CompletionKind};
use zed::CodeLabelSpan;
use zed_extension_api::serde_json::json;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, serde_json, Result};

const PACKAGE_NAME: &str = "zed-vue-standalone";
const SERVER_PATH: &str = "node_modules/zed-vue-standalone/dist/index.cjs";

struct VueExtension {
    did_find_server: bool,
}

impl VueExtension {
    fn ensure_npm_deps(&mut self, language_server_id: &zed::LanguageServerId) -> Result<()> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let version = zed::npm_package_latest_version(PACKAGE_NAME)?;
        let installed = zed::npm_package_installed_version(PACKAGE_NAME)?;
        if installed.as_deref() != Some(&version) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::npm_install_package(PACKAGE_NAME, &version)?;
        }

        self.did_find_server = true;
        Ok(())
    }
}

impl zed::Extension for VueExtension {
    fn new() -> Self {
        Self {
            did_find_server: false,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        self.ensure_npm_deps(language_server_id)?;

        let work_dir = std::env::current_dir()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default();
        let server_script = format!("{}/{}", work_dir, SERVER_PATH);
        let node_modules = format!("{}/node_modules", work_dir);

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![
                server_script,
                "--stdio".to_string(),
                format!("--node-modules={}", node_modules),
            ],
            env: Default::default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let initialization_options = LspSettings::for_worktree("vue", worktree)
            .ok()
            .and_then(|settings| settings.initialization_options)
            .unwrap_or_else(|| json!({}));
        Ok(Some(initialization_options))
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree("vue", worktree)
            .ok()
            .and_then(|settings| settings.settings)
            .unwrap_or_else(|| {
                json!({
                    "vue.inlayHints.inlineHandlerLeading": true,
                    "vue.inlayHints.missingProps": true,
                    "vue.inlayHints.optionsWrapper": true,
                    "vue.inlayHints.vBindShorthand": true,
                })
            });

        Ok(Some(settings))
    }

    fn label_for_completion(
        &self,
        _language_server_id: &zed::LanguageServerId,
        completion: Completion,
    ) -> Option<zed::CodeLabel> {
        let highlight_name = match completion.kind? {
            CompletionKind::Class | CompletionKind::Interface => "type",
            CompletionKind::Constructor => "type",
            CompletionKind::Constant => "constant",
            CompletionKind::Function | CompletionKind::Method => "function",
            CompletionKind::Property | CompletionKind::Field => "tag",
            CompletionKind::Variable => "type",
            CompletionKind::Keyword => "keyword",
            CompletionKind::Value => "tag",
            _ => return None,
        };

        let len = completion.label.len();
        let name_span = CodeLabelSpan::literal(completion.label, Some(highlight_name.to_string()));

        Some(zed::CodeLabel {
            code: Default::default(),
            spans: if let Some(detail) = completion.detail {
                vec![
                    name_span,
                    CodeLabelSpan::literal(" ", None),
                    CodeLabelSpan::literal(detail, None),
                ]
            } else {
                vec![name_span]
            },
            filter_range: (0..len).into(),
        })
    }
}

zed::register_extension!(VueExtension);

#[cfg(not(feature = "file_plugin"))]
compile_error!("file_plugin must be enabled for this crate.");

use crate::{CompilationUnit, Core, Dependency, FamilyOS, Plugin};

pub fn file_plugin(core: &Core) -> Option<Plugin> {
    let target = core.target();

    let mut file_plugin = Plugin::new("FilePlugin", core);
    file_plugin.with_default_includes();
    file_plugin.source("{generated}/plugins/src/FilePlugin/FilePlugin.c");

    match target.family() {
        FamilyOS::Apple => {
            // pharo-12: no common or osx sources; unix has the char conversion and file utils
            file_plugin.source("{sources}/plugins/FilePlugin/src/unix/*.c");
            file_plugin.dependency(Dependency::SystemLibrary("Foundation".to_string()));
        }
        FamilyOS::Unix | FamilyOS::Other => {
            file_plugin.source("{sources}/plugins/FilePlugin/src/unix/*.c");
        }
        FamilyOS::Windows => {
            // pharo-12: also has sqWin32Directory.c and fileUtilsWin.c
            file_plugin.source("{sources}/plugins/FilePlugin/src/win/*.c");
            file_plugin.define("WIN32_FILE_SUPPORT", None);
        }
    }

    file_plugin.into()
}

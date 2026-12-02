#[cfg(not(feature = "file_attributes_plugin"))]
compile_error!("file_attributes_plugin must be enabled for this crate.");

#[cfg(not(feature = "file_plugin"))]
compile_error!("file_plugin must be enabled for this crate.");

use crate::build_support::CompilationUnit;
use crate::{file_plugin, Core, Dependency, Plugin};

pub fn file_attributes_plugin(core: &Core) -> Option<Plugin> {
    let mut plugin = Plugin::extracted("FileAttributesPlugin", core);
    plugin.dependency(Dependency::Plugin(
        file_plugin(core).expect("Requires a file plugin"),
    ));
    // pharo-12: the FileAttributesPlugin uses FilePlugin headers (sqUnixCharConv.h on Unix),
    // as pharo-vm's cmake gets them by linking it with the FilePlugin
    if plugin.target().is_windows() {
        plugin.include("{sources}/plugins/FilePlugin/include/win");
    } else {
        plugin.include("{sources}/plugins/FilePlugin/include/unix");
    }
    plugin.into()
}

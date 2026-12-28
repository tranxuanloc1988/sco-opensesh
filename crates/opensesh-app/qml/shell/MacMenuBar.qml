// The native macOS menu bar (Sprint 20): one Labs.MenuBar in the main window, whose menus Cocoa
// moves to the global bar. Built from ActionRegistry, so the palette, the shortcuts and the
// menus stay one list (PLAN §6.4). "-" in a menu's id list is a separator; anything else must be
// a registered actionId — items of a missing action are skipped. App-menu items (Settings, Quit)
// carry a MenuRole so they migrate there. Only created on macOS (Loader in Main.qml): the
// ShortcutHost stays the only shortcut dispatcher on Windows/Linux, while here the native menus
// own the keys — a Shortcut with the same sequence would make Qt mark both ambiguous.
import QtQuick
import Qt.labs.platform as Labs
import cc.caixa.opensesh

Labs.MenuBar {
    id: bar

    // [menu title, action ids ("-" = separator)]. The app-menu roles are set per item below.
    readonly property var defs: [
        [qsTr("File"), [
            "tab.newLocal", "app.quickConnect", "-",
            "host.new", "host.newGroup", "host.import", "host.importSshConfig", "data.export", "settings.syncConflicts", "-",
            "workspace.save", "workspace.open", "-",
            "keychain.newIdentity", "keychain.generateKey", "keychain.importKey", "vault.lock", "vault.unlock", "-",
            "app.settings", "app.checkForUpdates", "app.update", "app.notifications", "app.openLogsFolder", "app.openConfigFolder", "-",
            "app.quit"
        ]],
        [qsTr("Edit"), [
            "terminal.copy", "terminal.paste", "-",
            "terminal.selectAll", "terminal.find", "-",
            "terminal.clearScrollback"
        ]],
        [qsTr("View"), [
            "view.hosts", "view.terminal", "view.sftp", "view.tunnels", "view.snippets", "view.keychain", "view.history", "-",
            "view.sidePanel", "view.toggleStatusBar", "-",
            "appearance.toggleTheme", "appearance.toggleDensity", "-",
            "terminal.zoomIn", "terminal.zoomOut", "terminal.zoomReset", "terminal.toggleHighlight", "-",
            "app.fullscreen"
        ]],
        [qsTr("Terminal"), [
            "app.commandPalette", "snippets.quick", "snippets.new", "-",
            "pane.broadcast", "pane.toggleReceiving", "pane.syncScroll", "-",
            "terminal.settings", "-",
            "desktop.releaseKeyboard", "desktop.ctrlAltDel"
        ]],
        [qsTr("Window"), [
            "tab.next", "tab.previous", "tab.nextAlt", "tab.previousAlt",
            "tab.goto1", "tab.goto2", "tab.goto3", "tab.goto4", "tab.goto5", "tab.goto6", "tab.goto7", "tab.goto8", "tab.goto9", "-",
            "tab.duplicate", "tab.rename", "tab.pin", "tab.reopenClosed", "-",
            "tab.close", "tab.closeOthers", "tab.closeLeft", "tab.closeRight", "-",
            "tab.moveLeft", "tab.moveRight", "tab.moveToNewWindow", "tab.moveToMainWindow", "-",
            "pane.splitRight", "pane.splitDown", "pane.close", "pane.zoom", "pane.equalize", "-",
            "pane.focusLeft", "pane.focusRight", "pane.focusUp", "pane.focusDown",
            "pane.resizeLeft", "pane.resizeRight", "pane.resizeUp", "pane.resizeDown",
            "pane.swapLeft", "pane.swapRight", "pane.swapUp", "pane.swapDown", "-",
            "focus.nextRegion", "focus.previousRegion", "focus.nextRegionAlt", "focus.previousRegionAlt"
        ]]
    ]

    // [{ title, items }] with items resolved to OsAction objects or "-".
    property var resolved: []

    function rebuild() {
        resolved = defs.map(function (def) {
            return {
                title: def[0],
                items: def[1].map(function (id) {
                    return id === "-" ? "-" : ActionRegistry.find(id);
                }).filter(function (item) {
                    return item !== null;
                })
            };
        });
    }

    Component.onCompleted: rebuild()

    Connections {
        target: ActionRegistry

        function onActionsChanged() {
            Qt.callLater(bar.rebuild);
        }
    }

    Instantiator {
        model: bar.resolved

        delegate: Labs.Menu {
            id: menu

            required property var modelData

            title: modelData.title

            Instantiator {
                model: menu.modelData.items

                delegate: Labs.MenuItem {
                    id: item

                    required property var modelData

                    separator: modelData === "-"
                    text: separator ? "" : modelData.text
                    enabled: separator || modelData.enabled
                    shortcut: separator || modelData.shortcut.length === 0 ? "" : modelData.shortcut
                    role: separator ? Labs.MenuItem.NoRole
                                    : modelData.actionId === "app.settings" ? Labs.MenuItem.PreferencesRole
                                    : modelData.actionId === "app.quit" ? Labs.MenuItem.QuitRole
                                    : Labs.MenuItem.NoRole
                    onTriggered: {
                        if (!separator)
                            ActionRegistry.trigger(modelData.actionId);
                    }
                }

                onObjectAdded: (index, object) => menu.insertItem(index, object)
                onObjectRemoved: (index, object) => menu.removeItem(object)
            }
        }

        onObjectAdded: (index, object) => bar.insertMenu(index, object)
        onObjectRemoved: (index, object) => bar.removeMenu(object)
    }
}

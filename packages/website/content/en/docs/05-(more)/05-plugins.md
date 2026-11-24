Content plugins add what Celesta does not ship itself: a kind of layer drawn from code of its own, or a component library such as a speech channel. A plugin is a folder you put on your computer; compositions import its components as `@celesta-plugin/<id>`.

Plugins are new and still change. They work in the desktop app's preview and in `celesta-exporter`, not in `@celesta.studio/web` or the CPU reference renderer.

## Install a plugin

A plugin is a folder with a `celesta-plugin.json`. The simplest place for one is your user plugin folder:

| OS | User plugin folder |
| --- | --- |
| Windows | `%APPDATA%\Celesta\plugins` |
| macOS | `~/Library/Application Support/Celesta/plugins` |
| Linux and others | `$XDG_DATA_HOME/celesta/plugins` (`~/.local/share/celesta/plugins` when unset) |

Celesta looks for plugins in this order, and of several plugins with the same id uses the first it finds:

1. Each `--plugin-dir` of the exporter.
2. Each folder of the `CELESTA_PLUGIN_PATH` environment variable (separated by `;` on Windows and `:` elsewhere).
3. In the desktop app, the open project's own plugin folders, once you trust it (see [Plugins that come with a project](#plugins-that-come-with-a-project)).
4. Your user plugin folder.
5. Folders you added in the desktop app's [Plugins tab](#the-plugins-tab).
6. The plugin folder that comes with Celesta: `plugins` beside the executable on Windows, `Contents/Resources/PlugIns` in the macOS app, and `../lib/celesta/plugins` from the executable's folder elsewhere.

A plugin says which versions of Celesta it works with. Celesta skips a plugin made for other versions, or one that does not say, and tells you why in the Problems tab, the [Plugins tab](#the-plugins-tab), and the output of `celesta-exporter` and the MCP server; get a release of the plugin made for your Celesta. A skipped plugin does not hide another one with the same id found later in this order, so a media plugin made for your Celesta further down the list is used instead. Neither does a plugin you turned off in the [Plugins tab](#the-plugins-tab).

A folder in 1, 2, 3, or 5 may be a plugin itself or hold several. Give `CELESTA_PLUGIN_PATH` absolute paths: a relative entry is skipped, since the folder it names would depend on where Celesta is started.

On macOS, Linux, and other Unix systems, Celesta does not use a folder in 3 to 6, or anything in a plugin from one, that other users can change (it is group- or other-writable, or belongs to neither root nor you): whoever can change a plugin's files can run code as the person who uses it. Remove the write permission with `chmod -R go-w`.

```sh
celesta-exporter --react film.tsx out.mp4 --plugin-dir ~/celesta-plugins
```

## Trust and approval

Opening a project runs its code on your computer, and a plugin runs its own. The desktop app therefore asks before either runs:

- **Projects.** The first time you open a project, the app asks whether you trust its folder, and evaluates nothing until you do. A project downloaded from the internet is marked as such in the question (Windows). Projects you create with **File > Create New Project** are trusted already. Trust covers that project's folder, but not a project in a folder below it that has its own `celesta.config.json`. It is remembered when the project root holds `celesta.config.json`; for a folder without one, it lasts until you quit the app, and the app asks again next time. Creating a project writes `celesta.config.json` for you.
- **Plugins.** A plugin in your user plugin folder, in a folder you added, or brought by a project runs only once you allow it. The app asks when it finds one, and asks again when its manifest or a file the manifest names (its program, module, or declarations) changes, such as after an update; other files in the plugin's folder are not checked. Until you allow a plugin, none of its code runs, and Problems says the plugin is waiting. A project that imports it still opens: the plugin's components draw nothing, so their layers are missing from the preview. Calling one of its other functions, such as in `prepare`, fails and says the plugin is waiting. Allowing it reloads the project with the plugin. Plugins named with `--plugin-dir` or `CELESTA_PLUGIN_PATH`, and the ones that come with Celesta, are not asked about.

Your choices are kept in `settings.json` in Celesta's settings folder: `%APPDATA%\Celesta` on Windows, `~/Library/Application Support/Celesta` on macOS, and `$XDG_CONFIG_HOME/celesta` (`~/.config/celesta` when unset) elsewhere.

`celesta-exporter` and the MCP server do not ask, but they follow the choices you made in the app. They search the folders above except a project's own, and skip a plugin you turned off. A plugin from your user plugin folder or a folder you added runs only once you allowed it in the app as it is now; otherwise they skip it and say it is waiting. An entry that imports a waiting plugin fails to load, with an error that names the plugin and how to allow it, so a layer is never left out of an export without your knowing. To use such a plugin without the app:

- pass `--allow-plugin <id>` to `celesta-exporter` (repeatable). It runs that plugin as it is now, for that export only, and saves nothing. A plugin you turned off in the app stays off.
- or name its folder with `--plugin-dir` or in `CELESTA_PLUGIN_PATH`, which are never asked about. This is how to give the MCP server a plugin you have not allowed in the app.

```sh
celesta-exporter --react film.tsx out.mp4 --allow-plugin flag
```

### Plugins that come with a project

A project can bring plugins in its own folders, listed in `celesta.config.json` at the project's root:

```json
{
  "plugins": {
    "paths": ["./plugins"]
  }
}
```

Each path is relative to the project root and must stay inside it. The desktop app searches these folders after `CELESTA_PLUGIN_PATH` and before your user plugin folder, once you trust the project. The folder holding `celesta.config.json` is also the project root the trust question names; without the file, the root is the entry's own folder. `celesta-exporter` does not search these folders, except for the plugins `celesta.lock` locks from them (see [Dependencies a project brings](#dependencies-a-project-brings)): pass the others with `--plugin-dir`.

## The Plugins tab

The desktop app looks for plugins each time it opens a project. The **Plugins** tab in the right dock lists every copy of a plugin it found, in sections:

- **This project**: the [registry plugins](#registry-plugins) the open project's `celesta.lock` names, once you trust the project. The heading shows the Celesta version the lock was resolved with.
- **Global**: the plugins installed from the registry for every project, and the ones that come with Celesta, marked **Bundled**. When two copies have the same id, each has a row, and the one that does not run says which one does, such as `Not used: Registry runs`.
- **Installed by hand**: plugins in a project's own folders, your plugin folder, a folder you added, or `CELESTA_PLUGIN_PATH`.
- **Added folders**: the folders you added.

Each row shows the plugin's id and version, then what it brings (Media, Content, or Components) and its state: on, off, waiting for your approval, Blocked by a security advisory, Deprecated, Yanked, Not installed, or No build for this computer. A row's button does what its state calls for: **Allow** a waiting plugin, **Download** a locked version that is not on this computer, or **Update to** the newer version the registry lists (for a locked plugin, only within the project's requirement). The row's **⋯** button holds the rest:

- **Turn Off** and **Turn On**. A plugin that is off does not run, in the app or in `celesta-exporter`, and the next plugin with its id in the search order is used in its place, if there is one: turning off a plugin in your user plugin folder goes back to the one that comes with Celesta, for example. A plugin waiting for approval does not give way like this, so a plugin you have not allowed cannot be replaced by one further down the list without you noticing;
- **Show Folder**;
- **Remove from this project** for a locked plugin, as `celesta plugin remove` does, and **Uninstall** for one installed for every project, whose download stays until `celesta plugin gc`.

The **⋯** button in the tab's toolbar has **Add Folder…**, to add a folder of plugins searched after your plugin folder, and **Open Plugin Folder**, which creates your plugin folder if needed. **Remove** beside an added folder takes it away again. **Reload Plugins**, also in the **File** menu, picks up a plugin installed while the app is open.

What you turn on or off, allow, or add is kept in `settings.json` with your other choices, and the project reopens with the plugins as they now are. Plugins that were skipped, and why, are listed at the bottom of the tab and in the Problems tab.

A plugin that draws layers runs as a program of its own, which Celesta starts when a frame needs it; that program comes with the plugin, one for each platform it supports.

## Use its components

```tsx
import { Composition } from '@celesta.studio/react';
import { Flag } from '@celesta-plugin/flag';

export default function Root() {
  return (
    <Composition width={1280} height={720} fps={30} durationInFrames={150}>
      <Flag src="./portrait.png" x={80} y={160} amplitude={0.1} />
    </Composition>
  );
}
```

An entry that imports a plugin no folder provides fails to load and names the plugin. A frame stays a function of its time: a plugin's layer depends only on its props and the frame, so preview, export, and scrubbing agree.

When a plugin's program does not start, or cannot open a layer's model, the preview shows the error in the Problems tab and does not ask the plugin again for every frame. After you fix the plugin, use **Reload Plugins**; after you fix a file the layer draws from, such as `<Flag>`'s `src`, the next frame tries again with the new file.

A plugin can tell you something about what a layer draws, such as a model's terms of use. The desktop app lists it in the Problems tab while the preview shows that layer, and again in the export's entry there once an export that drew it ends; `celesta-exporter` prints it once, as a `warning:` or, when it is only information, as a `note:`.

Project TypeScript support copies each plugin's declarations into `.celesta/plugins/`, so your code editor completes its props. When the desktop app opens a project, that includes the project's own plugins and plugins still waiting for your approval: declarations run nothing.

In the desktop app, a plugin can also offer its components in the **Add** menu, after Celesta's own elements. Choosing one adds it like an Image or a Rect: a component that takes a file asks for it first, and you drag where it goes. A component that takes a model file, such as a VRM avatar, accepts only the file types it lists (`Choose a .vrm file`) and draws its box at its layer's shape. The app writes the element with the plugin's import, such as `import { Flag } from '@celesta-plugin/flag'`.

## Registry plugins

A project can also name plugins from Celesta's plugin registry. The `celesta` command finds them, chooses their versions, records those in the project's `celesta.lock`, and downloads them into a folder Celesta manages, so you do not place their folders by hand, and the project gets the same plugin versions on another computer.

The registry is new. The official registry is `https://registry.celesta.studio`, and Celesta checks the registry's signed files against a key built into Celesta. When the registry cannot be reached, the commands that need it fail with `celesta: error: could not fetch …`; `remove`, `list`, `audit`, `gc`, and `install` of a lock whose plugins are already downloaded still work (`audit` then checks against the advisory list and the plugin listings fetched before). The plugin names on this page, such as `acme.charts`, are examples.

The desktop app does the same from its Plugins tab (see [In the app](#in-the-app)), and its preview and exports run the locked versions of a project you trusted. `celesta-exporter` and the MCP server read the lock too.

### In the app

The desktop app does what `celesta plugin` does, with the same rules, so a project set up in one works in the other.

**Find plugins.** Choose **Find plugins…** in the Plugins tab's toolbar, or **Find Plugins…** in the **File** menu, to open the plugin page in place of Assets. The left side lists the registry's plugins with their newest version; type in the search field to filter by id or description. Select one to see its details on the right: its kind and publisher, the targets it is built for, where it comes from, what this computer already has, any security advisories, and each version with its state (Published, Deprecated, Yanked, Withdrawn, or Blocked) and download size.

**Include pre-releases** beside the search field decides which version the page offers. It is on when the Celesta you run is itself a pre-release, and off otherwise, so someone on a stable Celesta does not get pre-releases by accident. Every first-party plugin is a pre-release today. The choice lasts until you quit the app. It does not change what an already written requirement allows.

**Install, add, or pin.** The buttons under the details depend on the plugin:

- **Install** puts a media plugin (a codec) in place for every project, as `celesta plugin install --global` does. **Pin to this project** locks that plugin's version into the open project as well, as `add --pin` does.
- **Add to this project** adds any other plugin to `plugins.dependencies` and `celesta.lock` and downloads it, as `celesta plugin add` does. It writes the requirement `^<version>` for the version it offers, such as `^0.10.0-alpha.3`.
- A button says **Installed** when you already have the offered version and **Update to** when you have an older one. For a plugin the project locks, **Update to** offers the newest version the project's requirement allows; when only a version outside it is newer, the button is disabled and says so, such as `celesta.config.json asks for ^0.2`. When no version can be offered, it is disabled and says why: no build for this computer, a version that needs another Celesta, or only pre-releases while Include pre-releases is off.
- The project buttons need a project that has `celesta.config.json` and that you trust. Otherwise they are disabled and say `Add plugins to a project with celesta.config.json`: Celesta does not create the file for you, because a plugin added to a folder without one would not run.

While it works, the button reads **Installing…** with the bytes downloaded under it. You can close the page; the row in the Plugins tab keeps showing the progress. When it finishes, Celesta finds its plugins again and reopens the project, with no message: the changed row is the feedback. A failure says what went wrong under the buttons, and the Problems tab has the details.

**Update and remove.** A row in the Plugins tab shows **Update to** when the registry lists a newer version. For a locked plugin it stays within the project's requirement, as `celesta plugin update` does, and the project reloads so the preview shows the new version at once. The row's **⋯** menu has **Remove from this project**, as `celesta plugin remove` does, and **Uninstall** for a plugin installed for every project.

**Opening a project whose plugins are not downloaded.** After you trust a project, Celesta checks its `celesta.lock`. When the locked plugins are not on this computer, it asks `Download 2 plugins for “film”?` and lists each plugin with its version and size. **Download** fetches them and reloads the project; **Not Now** opens the project without them. Celesta asks once per project each time you run the app. After Not Now, Problems lists the missing plugins and the **This project** heading offers **Download**.

**After you upgrade Celesta.** A first-party plugin follows Celesta's minor version, so a lock made with an older Celesta names versions that no longer load. Celesta says `“film” was locked with Celesta 0.9` and offers **Update Plugins**, which resolves again only the plugins that cannot load and rewrites the lock. When a plugin's requirement no longer allows any version that works, such as `^0.10.0-alpha.3` after an upgrade to 0.11, Celesta says so before it does anything, for each plugin: `Changes vrm in celesta.config.json from ^0.10.0-alpha.3 to ^0.11.0`. Choosing **Update Plugins** accepts those changes. If anything fails, `celesta.config.json` and `celesta.lock` are put back as they were. The **This project** heading offers **Update Plugins…** as well, for a project with no lock or an out-of-date one, and after you chose **Not Now**. Whenever an update finds a requirement that no version meets any more, Celesta asks `Update this project’s plugins?` and lists those changes before it makes them; nothing in `celesta.config.json` changes unseen.

**When a composition imports a plugin that is not here.** The preview fails with `no plugin "code" is installed: …`. When the project's `celesta.config.json` declares the plugin, the rest of the message says why it is missing and what installs it: the project has no `celesta.lock` yet, or the lock does not lock it yet (choose **Update Plugins…** in the **This project** heading), or the lock names it but no copy that can run is on this computer (trust the project and choose **Download**; Problems says why when a copy cannot run). Each case also names `celesta plugin install` for the project folder. A plugin the project does not declare says `(looked in CELESTA_PLUGIN_PATH)` instead: add it to the project with **Find plugins…**, or place it in a plugin folder.

**Blocked, Deprecated, and Yanked.** A plugin that a security advisory names does not run. Celesta shows a notification, `acme.charts 1.2.3 was stopped`, with the advisory and a button: **Update to** the fixed version when there is one, otherwise **Show in Problems**. **Update to** reaches a fixed version that is a pre-release even while Include pre-releases is off, and when the fix lies outside the project's requirement, Celesta asks before changing it, as above. A plugin that comes with Celesta says to update Celesta. The row says Blocked until the plugin is updated. A Deprecated plugin, with its replacement when the registry names one, and a Yanked version, which keeps working, are warnings in the Problems tab. So is an advisory list that is more than 7 days old.

Celesta looks for newer versions by reading one list that is the same for everyone, when a project opens and once a day, so the registry does not learn which plugins you use. A plugin's own listing is fetched only when you ask for something that needs it, such as its details, an update, or a download.

### The `celesta` command

The desktop packages put the command beside `Celesta-export` as `Celesta-cli` (`Celesta-cli.exe` on Windows, `Celesta.app/Contents/MacOS/Celesta-cli` on macOS), because `celesta` and `Celesta` would be the same name on a file system that ignores case. A source build and the Linux image name it `celesta`. This page and the command's own messages write it as `celesta`.

```sh
celesta plugin --help
```

Each command works on the project of the current folder: the nearest folder, going up, that holds `celesta.config.json`, or the current folder when none does. `--project <folder>` names another folder. Results go to standard output; warnings and errors go to standard error as `celesta: warning: …` and `celesta: error: …`. The command exits with status 0 when it succeeds, 1 when it fails, and 2 when its arguments are wrong.

### Declare a project's plugins

`plugins.dependencies` in `celesta.config.json` maps each plugin id to a version requirement, with Cargo's meaning: `"1.2"` allows 1.2.0 and any later 1.x (`^1.2`), `"0.2"` allows 0.2.x, and `"=1.2.3"` allows 1.2.3 alone. `plugins.targets` lists the systems the project has to work on, from `macos-aarch64`, `windows-x86_64`, `linux-x86_64`, and `any`; without it, the first three.

```json
{
  "plugins": {
    "dependencies": {
      "acme.charts": "1.2"
    },
    "targets": ["macos-aarch64", "windows-x86_64", "linux-x86_64"]
  }
}
```

`celesta plugin add` and `remove` write `plugins.dependencies` for you, and keep every other key of the file, in its order. For each requirement, Celesta chooses the newest version that matches it, works with the running Celesta, is neither yanked nor under a security advisory, and has a build for every target (or one for `any`). When no version has a build for every target, it chooses the newest one with a build for this computer and warns which targets it lacks.

A requirement matches a pre-release, such as `0.10.0-alpha.3`, only when it names a pre-release of the same version, as `@0.10.0-alpha.3` does. So `add` and `install --global` without a requirement skip pre-releases, and when a plugin has only pre-releases that the requirement would otherwise allow, the error names the one to ask for:

```text
celesta: error: no version of acme.codec satisfies *: only pre-releases match; ask for acme.codec@0.10.0-alpha.3
```

An entry without `celesta.config.json` has no registry dependencies: it uses only the plugins installed for every project.

### Dependencies a project brings

A dependency can also be a plugin in one of the project's [own folders](#plugins-that-come-with-a-project), such as one you build next to the composition:

```json
{
  "plugins": {
    "dependencies": {
      "code": "0.10.0",
      "flag": "0.1.0"
    },
    "paths": ["./plugins"]
  }
}
```

When `celesta plugin install` or `update` (or **Update Plugins…** in the app) locks the project, it first looks in `plugins.paths`, reading only the manifests. A plugin found there whose version meets the requirement is locked from its folder, without the registry: here `flag` from `plugins/flag`, while `code` comes from the registry. A project's own plugin is used even when the registry has a plugin with the same id. A dependency that neither has fails, and says what the folders hold: `flag is not in the registry, and plugins/flag holds version 0.2.0, which ^0.1.0 does not allow`.

Such a plugin has nothing to download, and its folder may be build output that you do not commit: build it on each computer before you open or export the project. It is still a project plugin, so it waits for your approval in the app as any project plugin does; `celesta-exporter` and the MCP server find it in its folder without `--plugin-dir`, and run it once you have approved it in the app or pass `--allow-plugin <id>`. When you change the plugin's version, run `celesta plugin install` again to lock the new one. A folder in `plugins.paths` that does not exist yet, as in a fresh checkout before the build, holds no plugin, so `celesta plugin install` still installs the registry's dependencies, and a plugin the lock already takes from that folder stays locked from it rather than from the registry; build the folder and run it again to lock its plugins.

### `celesta.lock`

The commands write `celesta.lock` beside `celesta.config.json`. It records each plugin's exact version, the registry it came from, the hashes of its build for every target, and the Celesta version it was resolved with. A plugin locked from a project folder is recorded under `local`, with its folder and exact version but no hashes. Commit it with the project and do not edit it: the same lock gives the same plugins on every computer that runs the same Celesta minor version (0.9.x, say).

Celesta looks for a locked version in its download folder right after the folders of `--plugin-dir` and `CELESTA_PLUGIN_PATH`, before every other folder in the [search order](#install-a-plugin), including the one that comes with Celesta. A downloaded plugin runs without the approval question, but only while its files are the ones that were installed. `celesta`, `celesta-exporter`, and the MCP server read a project's lock whether or not you trusted the project in the app.

### Commands

| Command | What it does |
| --- | --- |
| `celesta plugin search <text>` | Lists the registry plugins whose id or description contains the text, each with its newest version and description. |
| `celesta plugin info <id>` | Shows a plugin's publisher and roles, the license of its highest version (`license: not declared` when it declares none), then each version with the Celesta versions it works with, its targets, and its state (`published`, `deprecated`, `yanked`, `withdrawn`, or `blocked (<advisory>)`), then whether this project locks it and whether it is installed for every project. |
| `celesta plugin add <id>[@<req>]` | Adds the plugin to `plugins.dependencies`, locks it, and downloads it. Without a requirement, it writes the version it chose, such as `"1.2.3"` (1.2.3 or any later 1.x). When something fails, `celesta.config.json` and `celesta.lock` are left as they were. |
| `celesta plugin remove <id>` | Removes the plugin from `plugins.dependencies` and `celesta.lock`, without the network. Its download stays until `gc`. |
| `celesta plugin install` | Downloads what `celesta.lock` names. When the lock does not match `celesta.config.json` (there is none yet, or a requirement changed), it locks the project again first, keeping each locked version that still fits, and says `wrote celesta.lock`. |
| `celesta plugin install --locked` | Downloads exactly what the lock names, and fails rather than change the lock. |
| `celesta plugin install --offline` | Uses only what is already downloaded, and fails naming the first plugin that is not. |
| `celesta plugin install --global <id>[@<req>]` | Installs a media plugin for every project (see [Media plugins from the registry](#media-plugins-from-the-registry)). |
| `celesta plugin update [<id>]` | Chooses the newest versions the requirements allow, for every plugin or the one named, rewrites the lock, and prints each change, such as `acme.charts 1.2.3 -> 1.3.0`. |
| `celesta plugin list` | Lists the plugins this project locks and those installed for every project, each `installed`, `not installed`, `no build for <target>`, or `blocked (<advisory>)`, and marked `yanked` or `deprecated` when it is. |
| `celesta plugin audit` | Checks the locked and globally installed plugins against security advisories and the registry. It also starts verified, enabled plugin executables in the registry store to check whether they can answer the startup handshake. It prints its findings or `no problems found` (`no problems found in what could be checked` when it could not check a listing). It fails when a plugin is blocked, no longer distributed, or cannot launch. |
| `celesta plugin gc` | Removes the downloaded versions no project uses (see [Clean up downloads](#clean-up-downloads)). `--dry-run` says what it would remove. |

```sh
celesta plugin search chart
celesta plugin info acme.charts
celesta plugin add acme.charts@1.2
celesta plugin remove acme.charts
celesta plugin install
celesta plugin install --locked
celesta plugin install --offline
celesta plugin install --global acme.codec
celesta plugin update acme.charts
celesta plugin list
celesta plugin audit
celesta plugin gc --dry-run
```

`add` prints what it wrote and downloaded:

```text
added acme.charts 1.2, locked 1.2.3
installed acme.charts 1.2.3
```

In continuous integration, run `celesta plugin install --locked`. It installs the lock you committed and fails when the lock does not match `celesta.config.json` or names versions the running Celesta cannot load, so a build never runs other versions than yours.

#### JSON output for scripts

Add `--json` to `plugin list`, `plugin install` (including `--locked`, `--offline`, or `--global`), or `plugin audit`. Stdout contains one JSON object with `schemaVersion: 1`, `command`, `status` (`ok` or `error`), and a `plugins` array. Each plugin has a `scope` (`project` or `global`), `id`, `version`, and `status`. Warnings still go to stderr.

- **List:** `installed`, `missing`, `no_build`, or `blocked`, with `yanked` and `deprecated` flags and an `advisory` for a blocked version.
- **Install:** `installed`, `already_installed`, or `skipped` (`reason: "no_build"`) on success. A project install also reports `lockfile` (`written`, `satisfied`, or `unchanged`). On a failed install (exit 1), `lockfile: "written"` means `celesta.lock` was already saved. A failure identifies the affected plugin when its version is known.
- **Audit:** `ok`, `warning`, `skipped`, `blocked`, `withdrawn`, or `launch_failed`. Each entry has `listingChecked`, `launchChecked`, and `findings`, with a stable `code` and an `advisory` for a block. `launchChecked: false` means startup was not checked, for example because the plugin was disabled. The `plugin_launch_failed` finding includes the startup error (with plugin stderr when available) and a `hint` about how to fix it. For list and audit, `advisoriesAvailable` indicates whether a verified advisory list was available, including from cache.

Exit codes are unchanged: **0** for success (including non-blocking findings or skipped checks), **1** for failure, **2** for incorrect usage. On failure, branch on `error.code` rather than parsing `error.message`: for example, `plugin_missing` means an offline install needs a download, `plugin_blocked` means an install was blocked by an advisory, and `audit_failed` means at least one audit finding is blocking. Argument parsing failures return `invalid_arguments` without a `command` field.

### Media plugins from the registry

A media plugin (decoders, encoders, and muxers) serves every project, so you install it once with `--global`. Celesta records it in your `settings.json` and looks for it right after your user plugin folder:

```sh
celesta plugin install --global acme.codec
```

`add` refuses a media plugin and says to use `--global`. To lock a media plugin's version into one project instead, add it with `--pin`:

```sh
celesta plugin add acme.codec --pin
```

A pinned plugin chooses only which version of that id the project runs; which encoder or muxer is the default still follows [Which components write a video](#which-components-write-a-video). A locked version without a build for this computer, such as a pinned plugin made for one system, is not a lock problem: `install` skips it (`skipped acme.codec 1.0.0: no build for linux-x86_64`), `celesta-exporter` and the MCP server warn `celesta: skipped a plugin: the project locks acme.codec 1.0.0, which has no build for linux-x86_64; another copy of acme.codec is used if one is installed`, and the copy installed for every project, or another copy of that id, is used.

### Security advisories, deprecations, and yanked versions

The registry publishes a signed list of security advisories. A plugin version the list names does not run, wherever it was found: not in the desktop app, `celesta-exporter`, or the MCP server. `search`, `info`, `add`, `install` (except with `--offline`), `update`, `list`, and `audit` fetch the list once per run, wait for it at most 3 seconds, and otherwise use the list fetched before, which stays in force offline. They warn when no list has been fetched yet, and when the newest one is more than 7 days old:

```text
celesta: warning: the security advisory list is 9 days old; plugins under newer advisories may run
```

Run one of these commands while online to fetch a newer list.

A publisher can deprecate a version, which still installs with a warning that names the replacement when there is one (`acme.charts 1.2.3 is deprecated: … (use acme.graphs instead)`), or yank it: a yanked version is never chosen again, but a lock that names it keeps it and still downloads it, with the warning `acme.charts 1.2.3 is locked and has been yanked`. A version withdrawn from the registry cannot be installed, and one blocked by an advisory can be neither installed nor used, even when it is already downloaded: `install` fails with the reason (`` acme.charts 1.2.3 is blocked by advisory CELESTA-2026-0009; run `celesta plugin update acme.charts` ``), and `celesta plugin update <id>` chooses another version.

### When an export cannot use the lock

`celesta-exporter` and the MCP server read the `celesta.lock` of the entry's project, but never change it and never download anything. When the lock does not give the plugins the project declares, the export fails before it starts, with the error code `plugins_unsatisfied` under `--json`, and the message says what to run:

| Message | Fix |
| --- | --- |
| `` the project declares registry plugins but has no celesta.lock; run `celesta plugin install` `` | Run `celesta plugin install`, and commit the lock it writes. |
| `` celesta.lock does not match celesta.config.json for acme.charts; run `celesta plugin install` `` | A requirement changed, or the lock names a plugin the project no longer declares. Run `celesta plugin install`. |
| `` the project's locked plugins are not installed: acme.charts 1.2.3 (it is not installed); run `celesta plugin install` `` | The locked version is not downloaded on this computer, or its files changed (`its installed files differ from the lock`). Run `celesta plugin install`. When the reason is `it is blocked by advisory …`, run `celesta plugin update <id>` instead; when it is `it does not load with Celesta …`, run `celesta plugin update`. |
| `` the project's locked plugins are not installed: flag 0.1.0 (there is no plugin in plugins/flag); run `celesta plugin install` `` | A plugin the lock takes from a project folder is not in that folder. Build it there. When the reason is `plugins/flag holds version 0.2.0; …`, the folder holds another version than the lock: run `celesta plugin install` to lock it. |
| `` <project>/celesta.config.json: plugins.dependencies entry "acme.charts": … `` (or another message naming `celesta.config.json`) | The file is not valid JSON, or a requirement or target in `plugins` is not valid. Fix what the message names. |
| `` the project's celesta.lock could not be read: … `` | The lock is not valid JSON, or a newer Celesta wrote it in a lock format this one does not read (`… does not read; update Celesta`). Do not edit it: restore it from your version control, or update Celesta when the message says so. |
| `` celesta.lock was resolved with Celesta 0.9.0, and this is Celesta 0.10.0; acme.charts cannot load with it. Run `celesta plugin update` to resolve them again `` | The lock was made with another Celesta minor version. `celesta plugin update` chooses versions for this Celesta and rewrites the lock; commit it. |

A plugin with a locked id in a folder of `--plugin-dir` or `CELESTA_PLUGIN_PATH` is used instead of the locked version. When the locked version could not have run (it is not downloaded, say), the export does not fail: it goes on with the explicit copy and warns why the locked version was not used. This is how to try a build of a plugin you are making in a project that locks it.

A locked version you turned off in the [Plugins tab](#the-plugins-tab) gives way like any plugin you turned off: the export does not fail, it warns `celesta: skipped a plugin: the project locks acme.charts 1.2.3, which is turned off in your settings; another copy of acme.charts is used if one is installed`, and the next copy of that id in the search order is used. Turn it back on to use the locked version again.

### Clean up downloads

Downloaded versions stay in Celesta's download folder, `registry` beside your user plugin folder (`%APPDATA%\Celesta\registry`, `~/Library/Application Support/Celesta/registry`, or `$XDG_DATA_HOME/celesta/registry`), until `celesta plugin gc` removes them. Celesta remembers each project it locked or installed plugins for. `gc` keeps every version that a remembered project's lock names, that the current project's lock names, or that is installed for every project; it forgets a remembered project whose `celesta.lock` is gone, and removes downloads left unfinished more than an hour ago.

```text
removed acme.charts 1.0.0
removed 2 unfinished downloads
```

When a remembered project's lock cannot be read, `gc` removes nothing and names it. Fix or delete that lock, or remove the project from the list the error names (`.projects.json` in the download folder).

## Media plugins

Celesta's executables link no FFmpeg. Of the two FFmpeg builds, app packages
bundle only standard `ffmpeg` (LGPL): decoding, ProRes,
VP9, AAC, Opus, PCM and MP4/MOV/WebM muxing. An optional download adds
`ffmpeg-x264/libx264` (GPL H.264). The Linux Docker image bundles both plugins
and can export MP4 without the download. The base package can decode H.264 and
export ProRes/MOV and WebM (VP9 with alpha, Opus) without addons.

macOS also bundles `avfoundation`, and Windows `mediafoundation`, using their
system media frameworks under MIT/Apache-2.0. Their H.264 encoders outrank a
user-installed x264 download and provide default MP4 video when available;
the standard FFmpeg plugin supplies the muxer and AAC. On Linux, MP4 needs
`ffmpeg-x264`. Explicitly name `ffmpeg-x264/libx264` to choose it on any OS.
See the [export guide](/en/docs/export/).

Only `ffmpeg/libx264` moved: presets and commands that name it must use
`ffmpeg-x264/libx264`, which has no alias. `ffmpeg/opus` and `ffmpeg/vp9` keep
the IDs they had in earlier releases. Local builds may link a system FFmpeg
8.1.x, including GPL. Distribution builds check the license explicitly; the
optional program also rejects a build missing libx264. See [Build from source](/en/docs/build-from-source/).

### Optional codec downloads

Open the [release downloads](celesta:download/all) for your Celesta version and
choose the ZIP matching your OS and CPU architecture:

| Download | Adds | Needed for |
| --- | --- | --- |
| `ffmpeg-x264` | `ffmpeg-x264/libx264` (GPL) | libx264 H.264; required for MP4 on Linux |

Files are named `Celesta-plugin-ffmpeg-x264-<version>-<os>-<arch>.zip`
(for example `Celesta-plugin-ffmpeg-x264-0.10.0-macos-arm64.zip`). Use the same
release as the app. The ZIP contains one `ffmpeg-x264` folder with its
manifest, executable, native libraries and license notices; no separate FFmpeg
installation is needed.
From the release after 0.10.0, the Linux x64 download needs glibc 2.35 or
later: Ubuntu 22.04 LTS, Debian 12 or a later release. The 0.10.0 download
needs glibc 2.38 (Ubuntu 24.04 or later).

Extract it and copy the entire folder into your user plugin folder listed
above. Keep all files together. Open Celesta, choose **Reload Plugins** and
allow the added plugin when prompted. For command-line use, allow it in the
app first, pass `--allow-plugin ffmpeg-x264`, or pass its parent folder with
`--plugin-dir`.

Linux MP4 needs x264. macOS/Windows can use bundled native H.264. WebM needs
no download. Without an H.264 encoder, choose **QuickTime · ffmpeg** for
ProRes/MOV or **WebM · ffmpeg** for VP9, or export still images. Media decoding stays in the standard plugin. Browser
MP4 export uses WebCodecs and does not use these native plugins.

For other codecs and containers, the standard `ffmpeg` components take priority;
native components are used when explicitly named. H.264 is the exception:
AVFoundation and Media Foundation provide the default MP4 video when available.
Their decoders read files that FFmpeg cannot (see
[AVFoundation components on macOS](/en/docs/export/#avfoundation-components-on-macos)
and [Media Foundation components on Windows](/en/docs/export/#media-foundation-components-on-windows)).

A media plugin's manifest has `"roles": ["media"]` and `"protocol": 2`, and lists the components the plugin offers under `media`, each with an `id` and a `name` to show:

- `decoders` read files. Each lists the file types it reads in `extensions` (without the dot).
- `videoEncoders` and `audioEncoders` compress pictures and sound. Each lists the codecs it writes in `codecs`, as the part of a WebCodecs codec string before its first dot (`avc1` for H.264, `mp4a` for AAC), and a video encoder may list the pixel formats it takes in `inputFormats`.
- `muxers` write files. Each lists the `extensions` it writes, the codecs it takes in `video` and `audio` (a muxer without `audio` writes no sound), the codecs it writes by default in `defaultVideo` and `defaultAudio`, and `"trimsLeadingAudio": true` when it can hide sound placed before the start, which `--loop` uses.
- `priority` is optional: a whole number, `0` when absent. Among plugins from the same place (the ones you installed, or the ones that come with Celesta), a plugin with a higher `priority` has its decoders asked first and its muxers and encoders chosen as defaults first. The `ffmpeg` plugin that comes with Celesta has `"priority": 1`, so it goes before the other plugins that come with Celesta. A `priority` that is not a whole number is skipped with a reason, and the plugin is read as `0`.

```json
{
  "id": "ffmpeg",
  "name": "FFmpeg",
  "version": "0.10.0",
  "celesta": ">=0.10.0, <0.11.0",
  "protocol": 2,
  "roles": ["media"],
  "executable": { "macos-aarch64": "bin/celesta-codec-ffmpeg" },
  "media": {
    "decoders": [
      { "id": "ffmpeg", "name": "FFmpeg", "extensions": ["mp4", "mov", "webm", "mp3", "wav"] }
    ],
    "videoEncoders": [
      { "id": "prores", "name": "ProRes", "codecs": ["ap4h"], "inputFormats": ["rgba16"] }
    ],
    "audioEncoders": [
      { "id": "aac", "name": "AAC", "codecs": ["mp4a"] }
    ],
    "muxers": [
      { "id": "mp4", "name": "MP4", "extensions": ["mp4"], "video": ["avc1"], "audio": ["mp4a"],
        "defaultVideo": "avc1", "defaultAudio": "mp4a", "trimsLeadingAudio": true }
    ]
  }
}
```

The plugin's own `name` is optional: the display name the editor's export page shows beside a component, the plugin's `id` when absent. A component's `id` follows the rules for a plugin's id (see [Write a plugin](#write-a-plugin)) and is not used by another component of the same kind in the same plugin; Celesta skips a component that breaks this, says why, and keeps the plugin's other components. Components are named `<plugin>/<component>`, such as `ffmpeg-x264/libx264`. When a plugin runs, Celesta asks it to describe its components: whether each works on this computer (an FFmpeg built without libvpx says so for `vp9`, with the reason) and its settings. A plugin is either a media plugin or a content plugin: a manifest with both roles is skipped. A plugin made for the older `"roles": ["codec"]` is ignored, and Celesta reads no media through it: install a release of it made for your Celesta, or, in a source build, build `plugins/ffmpeg` again.

### Which decoder reads a file

Celesta uses every media plugin it may run, not only the first. To read a file, it asks the decoders that list the file's extension, in this order:

1. The decoders of plugins you installed: those from `--plugin-dir`, `CELESTA_PLUGIN_PATH`, your user plugin folder, and folders you added.
2. The decoders of the plugins that come with Celesta.
3. The decoders of a project's own plugins, once you trust the project and allow them.

Within each group, plugins with a higher `priority` go first, then plugins go in the search order above (so among the plugins that come with Celesta, `ffmpeg` goes first), and a plugin's decoders in the order its manifest lists them. A file whose extension no decoder lists, or that has none, goes to every decoder in this order. Project plugins come last, so a project's decoder gets a file only when the decoders before it that list the file's extension do not read it; a file whose extension only a project's decoders list goes to them alone. For the same reason, a project's media plugin cannot replace Celesta's bundled one: a project plugin with the id of a media plugin that comes with Celesta is not used.

When a decoder says the file is not one it reads, fails to read it, or its program does not start, Celesta asks the next one. A decoder whose program does not answer in time, or one stopped because you cancelled an export, ends the search: the file fails with that error, and no later decoder is asked. The first decoder that reads the file keeps it: its frames and audio come from that decoder from then on, and a later error there does not move on to another. A file that is known not to exist fails before any plugin starts; a path Celesta cannot check (for example, one that goes through a file as if it were a folder) is passed to the decoders. When no decoder reads a file, the error says the most it can: that the file was not found, that it has no video stream, or the first other error a decoder gave; when every decoder only said the file is not one it reads, the error names the decoders it tried, such as `no decoder could read <file> (tried ffmpeg/ffmpeg)`, and an export fails with the error code `unsupported_media`.

When a project's own plugin decodes files, the desktop app tells you: the Problems tab lists it as information, such as `my-decoder decodes 2 files in this project`, with the files, and the plugin's row in the [Plugins tab](#the-plugins-tab) says how many files it decodes.

### Which components write a video

An export takes its muxer from the output's extension, unless you name one with `--muxer`: the first muxer listing that extension among the plugins that come with Celesta, then among the plugins you installed, each by `priority` and then in the search order above (so `ffmpeg` goes first among the plugins that come with Celesta). Its `defaultVideo` and `defaultAudio` codecs then pick the encoders, unless you name them with `--video-encoder` and `--audio-encoder`: the first encoder that writes that codec and works on this computer, from the muxer's own plugin, then the plugins that come with Celesta, then the plugins you installed, each by `priority`. A project's own components are used only in the app, which loads the project's plugins: when you choose them on the export page, which marks them **(project)**, or when the project's [default preset](/en/docs/export/#export-presets) names them (and, for its encoders, when you choose its muxer). The command line and the MCP server never load a project's plugins. `--list-components` lists every installed component, and `--describe <plugin/id>` one component's settings; see [Choosing encoders and settings](/en/docs/export/#choosing-encoders-and-settings).

### With `cargo install`

Celesta also uses each media plugin program beside its own executable whose name starts with `celesta-codec-`, where `cargo install` leaves them, such as `celesta-codec-ffmpeg`, in name order. It asks each program for its manifest with `--manifest`, uses it only when none of the plugins Celesta found has the id it prints, other than a project's own, and counts it among the plugins that come with Celesta, so a project's plugin with that id cannot replace it either. It does not look there when that executable is in a Cargo build folder such as `target/release`: a source build uses the media plugin you build (see [Build from source](/en/docs/build-from-source/)). If you install Celesta with `cargo install`, install the media plugin too, so it lands beside the app; installing only `celesta-editor` or `celesta-exporter` leaves none. Until `celesta-codec-ffmpeg` is published to crates.io, install it from the repository with `cargo install --git https://github.com/mika-f/Celesta celesta-codec-ffmpeg` (FFmpeg 8.1.x development libraries are needed, as in [Build from source](/en/docs/build-from-source/)).

With `cargo install`, install optional encoders separately with their matching native environment, such as `celesta-codec-ffmpeg-x264`, which Celesta finds beside its executable in the same way. Installing the standard plugin alone does not add libx264 H.264 encoding. A `celesta-codec-ffmpeg-x264` built against an FFmpeg without libx264 (Fedora's `ffmpeg-free`, for example) refuses `--manifest`, so Celesta leaves it out. A program that gives no manifest counts as serving the plugin its name gives after `celesta-codec-` (`ffmpeg-x264` here), so naming `ffmpeg-x264/libx264` fails with `component_unavailable` and the reason `skipped at discovery (<program>): --manifest failed (…): <what the program said>` rather than `not installed`. Install it again against an FFmpeg with libx264. Each FFmpeg program (`celesta-codec-ffmpeg` and `celesta-codec-ffmpeg-x264`) takes only `--manifest`, `--check-build`, `--check-license`, `--help`, or `--version`, or no argument when Celesta starts it; any other argument prints its usage and exits with status 2, so a misspelled check fails rather than passing. `--help` (or `-h`) says that the program is a plugin Celesta starts as a subprocess, not a command to run by hand, and points to `celesta doctor`, `celesta export --list-components --check`, and `celesta export`; `--version` (or `-V`) prints the program's name and version. Both exit 0 without checking FFmpeg's components, so they work on a machine whose FFmpeg cannot export.

### Without a decoder

Without any media decoder, video and audio cannot be shown or exported. The Problems tab shows **No media decoder can run** and says why: a media plugin has no program for this computer, waits for your approval, or is turned off, the media plugins found declare no decoder, or none was found. With no media plugin at all, no muxer writes a video, so a video export fails at once with the error code `unsupported_output` and a hint to install the media plugin; a still export, or a video export whose media plugins have no decoder, fails with `no_decoder` when it reads a video or audio file.

### Shared memory and other FFmpeg builds

Video frames cross memory Celesta shares with the media plugin's process, which no other process or user can open, rather than the plugin's pipes, when the plugin supports it (the `ffmpeg` plugin does from Celesta 0.10): the frames a decoder sends Celesta, and the frames an export sends a video encoder. An export sends its video encoder up to three frames ahead, in shared memory or through the pipe, so Celesta renders the next frames while the plugin encodes the earlier ones; for very large frames, such as 8K, it sends fewer, so that the frames waiting stay within 256 MiB. A plugin or video encoder that does not support it and decoded frames larger than 4096×2560 go through the pipe. So do exported frames of more than about 33 megapixels (such as 8192×4320): the shared memory holds a frame in the largest format the encoder accepts (16-bit RGBA for the `ffmpeg` plugin's encoders) and stays within 256 MiB. When Celesta cannot set up the shared memory itself (the system refuses to create it or to hand it to the plugin's process), the frames go through the pipe, and Celesta prints `celesta: frames go through the pipe:` with the reason once on stderr. If a media plugin misbehaves with it, set the environment variable `CELESTA_CODEC_SHARED_MEMORY=0` where you start Celesta to keep every frame, decoded or exported, in the pipe.

For an A/B comparison of the same export, set `CELESTA_DECODE_YUV=0` before starting Celesta to request only RGBA8 decoded frames, even when the GPU path would accept YUV. Unset or any other value keeps the usual pixel-format negotiation. This does not change encoding or the plugin's RGBA conversion.

For GPU export, opaque `ffmpeg/vp9` can take YUV420P readback directly, without the plugin's RGB→YUV conversion, when the GPU supports it and is not a software renderer. VP9 with **Keep alpha** enabled (the default) and ProRes still take RGBA16. Set `CELESTA_EXPORT_YUV=0` before starting Celesta to disable YUV readback offers for every encoder: VP9 falls back to RGBA16, and x264 to RGBA8 (RGBA16 for 10-bit). Unset or any other value preserves normal negotiation. This switch does not affect decoding.

The `ffmpeg` decoder can answer NV12 or I420. On macOS, `avfoundation`, and on Windows, `mediafoundation`, can answer NV12 for offered, even-sized, upright 8-bit 4:2:0 H.264 and HEVC Main SDR video with a supported BT.601/709 matrix, BT.601/709-compatible primaries and transfer (or untagged), and left chroma siting. Other sources and RGBA-only offers keep its existing RGBA conversion; alpha, rotated, HDR and 10-bit sources do not take this NV12 path. Media Foundation disables its video processor for NV12 and verifies the negotiated matrix/range; its other sources keep the existing RGB32 reader.

To use your own build, use a separate prefix for each variant and the environment variables in [Build from source](/en/docs/build-from-source/). Build the desired plugin with `node scripts/plugins/build.mts plugins/ffmpeg-x264 --out <your user plugin folder>` (or `plugins/ffmpeg` for the standard build). The user folder is searched before bundled plugins, and the app asks before running them. Only `ffmpeg-x264` ships `LICENSE-GPL-2.0` and `GPL-SOURCE-OFFER.md`; `ffmpeg` ships `LICENSE-LGPL-2.1` and `FFMPEG-SOURCE.md`. Both builds retain `LICENSE-MIT` and `LICENSE-APACHE`. The repository root contains only Celesta's MIT/Apache license texts; FFmpeg GPL/LGPL texts live under the relevant plugin folders. In a package, they remain in each plugin's `licenses/` folder and describe the linked FFmpeg build. Update source and relinking materials to match any build you distribute.

## Samples

The repository's `examples/plugins` has three plugins to start from:

| Plugin | What it shows |
| --- | --- |
| `flag` | A layer drawn by a plugin program: an image waving like a flag, as textured meshes Celesta draws. |
| `turntable` | A layer drawn in 3D by a plugin program: a checkered cube turning on a turntable, toon-shaded by the plugin's own WGSL material under a light and outlined, with a see-through pane and a cut-out leaf, as a scene Celesta draws with depth. |
| `beep-voice` | A plugin with only components: a speech channel that voices `planDialogue()` lines in game-style beeps instead of a speech engine, with lip sync. |

```sh
pnpm install && pnpm run build:runtime       # once, at the repository root
node scripts/plugins/build.mts examples/plugins/flag examples/plugins/turntable examples/plugins/beep-voice
node scripts/plugins/build.mts plugins/ffmpeg plugins/ffmpeg-x264   # the media plugin, which writes the MP4
cargo run -p celesta-exporter -- --react examples/plugins/flag/demo.tsx flag.mp4 --plugin-dir examples/plugins/dist --plugin-dir plugins/dist
cargo run -p celesta-exporter -- --react examples/plugins/turntable/demo.tsx turntable.mp4 --plugin-dir examples/plugins/dist --plugin-dir plugins/dist
```

The second `--plugin-dir` gives the exporter the media plugin, whose build needs the FFmpeg development libraries (see [Build from source](/en/docs/build-from-source/)).

A plugin can live in a repository of its own. Its program depends on the `celesta-plugin` crate from crates.io (`celesta-plugin = "0.10"`), which links nothing of Celesta. Its module still needs a checkout of the Celesta repository to build, because the `@celesta.studio/*` packages are not on npm: build it with the checkout's `node scripts/plugins/build.mts <the plugin's folder>`. The samples' [`README.md`](https://github.com/mika-f/Celesta/blob/main/examples/plugins/README.md) says what the script expects of such a plugin.

## The VRM plugin

The `vrm` plugin draws VRM 1.0 avatars (`.vrm`) in 3D, toon-shaded with MToon as UniVRM draws it, with expressions, blinking, lip sync, eyes that follow a target, motion clips (`.vrma`), and swinging hair and clothes. It is a first-party plugin in the [registry](#registry-plugins), with a build for each of `macos-aarch64`, `windows-x86_64`, and `linux-x86_64`, and its versions follow Celesta's:

```sh
celesta plugin add vrm                  # on a pre-release, name it: vrm@0.10.0-alpha.4
```

The desktop app reads the `celesta.lock` of a project you trust (saved trust, with `celesta.config.json`) and runs the locked versions, and offers to download them when you open such a project whose locked plugins are not downloaded.

The same goes for the first-party component plugins `aivis-speech`, `code`, `coeiroink`, `lottie`, `score`, `sharevox`, and `voicevox`, each described on its own page.

If generating tangents for an MToon normal map exceeds the loading limits, the avatar still opens. Celesta warns which mesh primitive uses default tangents instead; its normal-map shading may look different.

To build it from the repository's `plugins/vrm` instead, build it, then install the folder it writes:

```sh
pnpm install && pnpm run build:runtime       # once, at the repository root
node scripts/plugins/build.mts plugins/vrm   # writes plugins/dist/vrm
```

Copy `plugins/dist/vrm` into your user plugin folder, or pass `plugins/dist` to the exporter with `--plugin-dir`. Building needs Rust and Node.js, as building Celesta does. To export video with a source build of the exporter, build the media plugin into the same folder too, `node scripts/plugins/build.mts plugins/vrm plugins/ffmpeg plugins/ffmpeg-x264`, so that `--plugin-dir plugins/dist` gives the exporter both; the media plugin needs the FFmpeg development libraries.

```tsx
import { Composition } from '@celesta.studio/react';
import { Vrm } from '@celesta-plugin/vrm';

export default function Root() {
  return (
    <Composition width={1920} height={1080} fps={30} durationInFrames={180}>
      <Vrm src="./avatar.vrm" camera="bust" lookAt="camera" expressions={{ happy: 0.4 }} mouth="a" />
    </Composition>
  );
}
```

| Prop | What it does |
| --- | --- |
| `src` | The `.vrm` file (VRM 1.0). |
| `width`, `height`, `aspect` | The layer's size in pixels. Give both, or one and `aspect` (width over height, 16:9 by default) for the other. `aspect` alone keeps the width at 1920; without any of them, 1920×1080. Each side, given or computed, must be from 1 to 16384 pixels, or `<Vrm>` throws. The avatar is drawn at that resolution: the layer is not scaled up from a smaller one. |
| `expressions` | Expression weights from 0 to 1, by VRM preset (`happy`, `angry`, `sad`, `relaxed`, `surprised`, `aa`, `blink`, …) or by the model's own custom names. They win over `blink` and the mouth. |
| `mouth` | A mouth shape (`'a'`, `'i'`, `'u'`, `'e'`, `'o'`, or `'closed'`), or vowel weights such as `{ aa: 0.5, oh: 0.3 }`. It sets all five vowels (`aa`, `ih`, `ou`, `ee`, `oh`): the ones it leaves out are 0, so a motion's mouth does not show through. |
| `lipSync`, `mouthSmoothing` | A lip-sync track (from `loadLipSync()`, or a spoken line's `lipSync`), used when `mouth` is not given, its shapes blended over `mouthSmoothing` frames (2 by default; 0 snaps). Like `mouth`, it sets all five vowels, so the mouth closes when the voice is silent. |
| `blink` | Automatic blink timing, seeded like a character portrait's. Set `false` to let a clip supply blinks instead. |
| `lookAt` | Where the eyes look: `'camera'`, a point `[x, y, z]` in the avatar's space, or `{ yaw, pitch }` in degrees (positive yaw to the avatar's right, positive pitch up). Without it, straight ahead. |
| `camera` | `'full'` (the default: the whole avatar), `'bust'` (from the waist up, starting at the humanoid's spine bone), `'face'`, or `{ position, target, fov?, near?, far? }` in the avatar's space (`fov` in degrees, 30 by default). |
| `lights` | `{ directional: [{ direction, color, intensity }], ambient }`, up to four lights (a fifth throws), colors as `#rgb` or `#rrggbb`. It replaces the reference light, so without `ambient` the ambient light is black. Without `lights`, the plugin's reference light: Unity's default directional light from the upper front and its default ambient color. A light's `intensity`, and its color times that intensity, must stay finite as 32-bit floats; otherwise the frame fails with an error naming `lights.directional[i].intensity`. |
| `motion` | One `.vrma` clip, played once from frame 0 of the enclosing sequence, then held at its last pose. Do not combine with `motions`. |
| `motions` | VRM animations (`.vrma`) on the timeline: `[{ src, from?, loop?, fadeIn? }]`. `from` is the frame of the enclosing sequence the motion starts on (0 by default), and `fadeIn` the frames over which it blends in from the motion before it (0 by default). A non-finite `from`, or a negative or non-finite `fadeIn`, throws. |
| `tracks` | Keyframed turns of humanoid bones on top of the motions: `{ head: { yaw: [{ frame, value, easing? }, …] }, … }`, with `pitch`, `yaw`, and `roll` in degrees, and `x`, `y`, and `z` in metres for `hips` only. Eye bones cannot be tracked if the avatar's lookAt turns them. |

The avatar's space is the file's: metres, +Y up, the avatar facing +Z with its left at +X, its feet near 0. The presets frame the avatar as it stands at rest, on the layer's shape; `full` fits its whole width too, so a prop held far out to one side moves the avatar off center.

When it opens a model, the plugin reports the model's terms of use as notices, one line each: who made it, its licence, and each term. A term that likely forbids what you are making is a `warning`: the avatar only for its author or for people the author licenses separately, no commercial use, or a credit required (the line says whom to credit where the video is published). A term the file leaves out counts as VRM 1.0's default, which is the strictest. The plugin draws the avatar either way: whether your use is allowed is for you to decide.

Meshes the file marks as first-person only (such as a body without a head, for the wearer's own view) are hidden, as UniVRM's third-person camera hides them. When the file marks one node more than once, its first mark counts, as in UniVRM, and each later one is a warning.

Other warnings point out parts of the file the plugin does not use as written: primitives it does not draw, textures a material is drawn without, and morph target binds it ignores. The plugin also skips and warns about unknown humanoid bone or expression preset names; required humanoid bones must still be present. Each kind of warning, including repeated first-person marks, is listed up to 20 times, then one line counts the rest (`and 12 more primitives that are not drawn`).

A material's emission is brightened by `KHR_materials_emissive_strength` when the material has it, and otherwise by `VRMC_materials_hdr_emissiveMultiplier`, as UniVRM reads them. A multiplier that is not a finite number refuses the model, and the message names the field.

Materials the file gives in plain glTF PBR (often metal or glass parts) are drawn as their flat base color for now, and a note names them. Not supported yet: VRM 0.x files, which the plugin refuses with a message saying how to convert them to VRM 1.0 (with UniVRM or the VRM Add-on for Blender).

Avatars and animation clips may list supported VRM extensions in glTF's `extensionsRequired`. An unsupported required extension still prevents the file from opening.

The plugin refuses a file over 1 GiB, or one whose glTF JSON is over 64 MiB; a `.vrm`'s JSON is a few MB. `src` also opens a glTF JSON file (`.gltf`) whose buffers are embedded as `data:` URIs, but there the buffers are part of the JSON, so the whole file is capped at 64 MiB. A file whose buffers or images are in other files is refused.

The plugin writes the model's textures as image files to a cache, and Celesta reads them from there. The cache is `celesta-plugin-vrm` in your user cache folder (`%LOCALAPPDATA%` on Windows, `~/Library/Caches` on macOS, `$XDG_CACHE_HOME` or `~/.cache` elsewhere). To put it somewhere else, set `CELESTA_VRM_TEXTURE_CACHE` to an absolute path. The plugin refuses to open the model when the cache is a relative path, a symbolic link, not a folder, or (outside Windows) another user's or writable by others, and the message names the variable. Each time a model opens, the plugin removes the images no model has used for 30 days, and then, while the images take more than 2 GiB, the least recently used ones. Images used in the last day stay, so a model open in another window or an export running alongside never loses its textures. The plugin removes only the image files it wrote, and the temporary files a crashed write left behind, so other files in a folder you name with `CELESTA_VRM_TEXTURE_CACHE` stay. To empty the default cache yourself, delete its `celesta-plugin-vrm` folder while Celesta is closed. In a folder of your own, delete only the files named with 64 hexadecimal characters and `.png`, `.jpg`, `.webp`, or `.tmp`.

In the desktop app's Add menu, **VRM avatar** asks for a `.vrm` file and draws its box at 16:9.

### Motion, constraints, and spring bones

Use `motion` to play a single clip. It is shorthand for `motions={[{ src: './wave.vrma' }]}`.

```tsx
<Vrm src="./avatar.vrm" motion="./wave.vrma" />
```

`motions` plays VRM animation clips (`.vrma`, `VRMC_vrm_animation` 1.0), retargeted onto the avatar as UniVRM retargets them: each bone turns from its rest as it does in the clip, and the hips travel as far as the clip's do, scaled by the avatar's hips height over the clip's. Motions run in `from` order, and each plays until the next one starts. Before the first, the avatar stands at rest. A motion with `loop` repeats; without it, its last pose holds. Expression weights in a clip apply too, but the ones you set in `expressions` win, and `mouth` or `lipSync` sets every vowel: with either, the clip's mouth never shows. Without them, the clip moves the mouth.

Use `motions` instead to loop an idle clip, fade into a wave at frame 90, then fade back to idle at frame 180. Adjust the return frame to the length of your wave.

```tsx
<Vrm
  src="./avatar.vrm"
  motions={[
    { src: './idle.vrma', loop: true },
    { src: './wave.vrma', from: 90, fadeIn: 12 },
    { src: './idle.vrma', from: 180, loop: true, fadeIn: 12 },
  ]}
/>
```

`tracks` adds keyframed turns after the motions, in the bone's own frame from rest: the angles turn as `lookAt`'s do (as in UniVRM): `yaw` turns it to the avatar's right, `pitch` lifts it to look up, and `roll` tilts its top toward the avatar's right. Negative values turn the other way: a negative `yaw` turns to the left, a negative `pitch` nods down. `x`, `y`, and `z` on `hips` move the whole avatar, in metres. A keyframe's `frame` is a frame of the enclosing sequence; a fractional one is rounded to the nearest frame. Eye tracks are rejected if the avatar's lookAt turns the eye bones, even when the `lookAt` prop is omitted. Tracks still work with expression-based lookAt. You can also use `tracks` on its own to make the avatar nod without a VRMA clip:

```tsx
<Vrm
  src="./avatar.vrm"
  camera="bust"
  tracks={{
    head: {
      pitch: [
        { frame: 0, value: 0 },
        { frame: 12, value: -15, easing: 'ease-in-out' },
        { frame: 24, value: 0, easing: 'ease-in-out' },
      ],
    },
  }}
/>
```

The avatar's node constraints (parts that follow other parts, such as a twisting sleeve) follow every frame, in UniVRM's order. Its spring bones (hair, skirts, and other swinging parts) are stepped on a fixed 60 Hz clock from the start of the layer, so any frame is the same however you reach it: scrubbed to, played in order, or exported at 30 or 60 fps. Keep `motions` and `tracks` the same across a layer's frames: the plugin keeps the springs' progress for each set of them, and data that changes every frame makes every frame step the springs again from the layer's start. Put values that change per frame in `expressions`, `mouth`, and `lookAt`, which the springs do not read.

Clips to try: `test.vrma` from [pixiv/three-vrm](https://github.com/pixiv/three-vrm) (`packages/three-vrm-animation/examples/models`, MIT), and VRoid Project's free VRMA motion pack on BOOTH (pixiv). The motion pack's terms allow commercial use but not redistributing the files, and ask for the credit "Animation credits to pixiv Inc.'s VRoid Project" (in Japanese, 「キャラクターアニメーション: ピクシブ株式会社 VRoidプロジェクト」) where the video is published. Check each clip's terms before you publish a video with it.

Limits you may meet:

- A layer opens at most 256 different clips, whose files take at most 1 GiB together, and whose animation keys take at most 1 GiB once read.
- The springs are stepped up to 4 hours into a layer; a later frame fails with an error saying so. An avatar whose springs are expensive to step (about ten thousand nodes, or a few thousand spring–collider checks, say) reaches less: the plugin warns of it when it opens the model, and a frame past its reach fails, naming the time it reaches.
- Not read: the angle limits of `VRMC_springBone_limit` (the plugin warns when the model has them, and those joints swing past their limits), a clip's `lookAt` animation, and any glTF animation but a clip's first. The springs do not react to `lookAt` or expressions.
- There is no foot IK: as in UniVRM, a clip whose rest pose stands a little higher or lower than its animation, or an avatar whose legs are long or short for its hips' height, can leave the feet a few centimetres into or above the floor.

## Write a plugin

A plugin has up to two parts, in any language:

- **Components** (`module` and `types` in the manifest): an ES module and its declarations. Celesta bundles the module into the entry, and its `react` and `@celesta.studio/*` imports use the app's own. A component draws a layer the program fills with `<PluginLayer>` from `@celesta.studio/react`: `plugin` is the plugin's id, `assets` the files the program reads by name, `data` the JSON it gets with the frame, and `time` the time it draws (the enclosing sequence's by default); the other props place the layer, as any layer's do. A speech channel needs nothing else: it runs in `prepare()` like `@celesta-plugin/voicevox` and returns lines with `audio` and `lipSync`.
- **A program** (`executable`, one per platform): it reads requests on standard input and answers on standard output. For a layer it returns, for a given time, either 2D textured triangle meshes with their colors, masks, and blending, or a 3D scene. Meshes can blend with the canvas below in any of twenty color blends (the layer blend modes, plus add glow, linear burn, and linear light), each drawn over, atop, or out of what is below, or conjoint or disjoint with it; they can be gathered into groups (up to 8 deep) that are drawn on a canvas of their own and composited as one, with their own opacity, colors, mask, and blending; a texture can read as transparent past its edges instead of repeating its edge texels; and a mask is a list of meshes applied in order, each adding to the mask or cutting out of it, optionally only where its alpha is above a threshold. A plugin that uses these must declare a `celesta` range that starts at the Celesta release that brought them (the build script writes it from the Celesta it builds against): an older Celesta would draw its meshes wrong without an error. A scene is skinned, morphing triangle geometry with materials, seen through a camera it places. Celesta draws them; scenes get depth, anti-aliasing, and opaque, cut-out, and see-through materials. A material is either Celesta's unlit material or one the program brings, written in WGSL against Celesta's material interface, which can shade with the directional lights and ambient light the program sends and add an outline. Celesta checks that WGSL before compiling it: it may not bind resources of its own or declare entry points, workgroup variables (`var<workgroup>`, which are for compute shaders), pipeline-overridable constants (`override`), names WGSL already predeclares (such as `clamp` or `vec4f`), or names starting with `celesta` in any letter case. Each frame can also change a material's parameters, as a model's material animation does, and can set the layer's canvas size for that frame in place of the model's (each side from 1 to 16384 pixels), so a component can pass the resolution it wants in the layer's data. Each texture, for meshes or a scene, is 1 to 8192 pixels a side (the GPU's limit): Celesta reads an image file's size before decoding it and refuses a larger or empty texture as the layer's error. An image file is given by its absolute path: the program runs in its own folder, but Celesta opens the file from its own, so it refuses a relative path, naming the texture. Every number in a model's vertex data must be finite: positions, normals, texture coordinates, tangents, and joint weights, and the offsets of morph targets. Celesta refuses a model with a NaN or an infinity there when it opens it, and the message names the geometry (or mesh), the stream, and the vertex, such as `geometry 0's normals are not finite at vertex 12`. A frame must depend only on the model, the time, and the layer's data: Celesta may ask for the same frame again, such as when it renders it again or exports it. Celesta waits a limited time for each answer: 30 seconds for the program to start and for a frame, 2 minutes to open a model, and 5 seconds to close one. Celesta closes a model that no layer has drawn in 300 renders in a row (about five seconds of playback or export at 60 fps), and opens it again if a layer draws it later. A program that does not answer in time is stopped and reported, with the last lines it wrote to standard error, and is started again when it is next needed. Cancelling an export stops the programs it runs at once, even in the middle of a frame, and **File > Reload Plugins** (or opening another file) stops the ones the preview was running. When it opens a model, the program can also return notices, such as the model's terms of use, which Celesta shows as above. Rust programs can use the `celesta-plugin` crate, whose `serve` keeps standard output for the answers on Windows, macOS, and Linux: whatever else the program, or a library it loads, prints there goes to standard error. The protocol itself is plain length-prefixed JSON.

The paths in the manifest (`module`, `types`, and each `executable`) are relative to the plugin's folder and may not leave it. Write them with `/`; a `\` is read as a separator too, on every platform, so `js\index.js` names the same file on Windows, macOS, and Linux.

To offer components in the desktop app's Add menu, list them in the manifest's `components`:

```json
"components": [
  { "name": "Flag", "label": "Flag", "src": "image", "props": { "amplitude": 0.06 } }
]
```

`name` is the component the module exports: a capital letter, then letters, digits, or `_`. `label` is what the menu says (the name when absent). With `src` (`"image"` or `"video"`), the component is added like an Image: the app asks for a file and writes `src`, `x`, `y`, and `width`. `"src": "model"` is for a file the plugin reads itself, such as a 3D model: list the file types it takes in `extensions` (lowercase letters and digits without the dot, each once, such as `["glb"]`), and give its layer's width over its height in `aspect` (from 1/16384 to 16384; required) so the app draws the box at that shape. The app then accepts only a file of those types and writes `src`, `x`, `y`, and `width` as for an Image. Since it writes no `height`, the component's own default aspect must equal `aspect`, or the layer will not match the box that was drawn. Without `src`, the component is drawn as a box and gets `x`, `y`, `width`, and `height`. `props` are written after those: names made of letters, digits, and `_`, with strings, numbers, and booleans as values, and none of the props the drawing writes. A manifest with `components` needs a `module`.

Every manifest gives `celesta`, the Celesta versions the plugin works with, as a Cargo version range such as `">=0.10.0, <0.11.0"`. It covers what the program relies on beyond the protocol (`protocol` is the format of its messages alone: `1` for a content plugin, which stays `1` while features such as 3D scenes are added on top of it, and `2` for a [media plugin](#media-plugins)) and the `react` and `@celesta.studio/*` APIs the module uses, which come with Celesta at its version. A pre-release of Celesta, such as `0.10.0-beta.1`, is in a range only when a bound of the range names a pre-release of the same version, as in `">=0.10.0-beta.1, <0.11.0"`. The repository's `scripts/plugins/build.mts` writes the range for you, from the Celesta it builds against up to that Celesta's next minor release (before 1.0) or next major release.

A manifest may give `license`, the license the plugin is distributed under, as an [SPDX license expression](https://spdx.github.io/spdx-spec/v3.0.1/annexes/spdx-license-expressions/): `"MIT"`, `"MIT OR Apache-2.0"` when the user may choose, `"(MIT OR Apache-2.0) AND LGPL-2.1-or-later"` when several apply together. It describes the plugin as you distribute it, with what it bundles, not its source alone. For a license outside the [SPDX license list](https://spdx.org/licenses/), such as a proprietary one, write an identifier of your own that starts with `LicenseRef-` and say what it names in `licenseRefs`:

```json
{
  "license": "GPL-3.0-only OR LicenseRef-Acme-Commercial",
  "licenseRefs": {
    "LicenseRef-Acme-Commercial": { "name": "Acme Commercial License", "url": "https://acme.example/license" }
  }
}
```

Each `LicenseRef-` identifier in the expression needs an entry with a `name`; `url` is optional and starts with `https://`. Celesta itself does not read these fields. The registry checks them when a version is published and refuses one it cannot read: write `AND`, `OR`, and `WITH` in capitals with single spaces, spell identifiers as the SPDX list does, and use the current ones (`GPL-2.0-only` or `GPL-2.0-or-later`, not the deprecated `GPL-2.0`). The registry's site and `celesta plugin info` show the license; a version without one is shown as not declared. In a repository plugin, `plugin.json` takes the same two keys and `scripts/plugins/build.mts` copies them into the manifest (its `licenses` key is separate: the license files to copy into the plugin's `licenses/` folder).

A plugin's id uses lowercase letters, digits, `-`, `_`, and `.`, and starts with a letter or digit; `builtin` is reserved for what Celesta has built in. Every file its manifest names is a relative path inside the plugin's folder, without `..` and without a link that leads out of it. Celesta skips a plugin that breaks these rules, has no `celesta` range or a range that leaves out the running Celesta, gives a `protocol` other than its role's, has both the content and media roles, or has a component that breaks the rules above, and says why.

The samples' READMEs walk through both parts. The repository's `docs/handoff/2026-11-01-plugin-system.md` describes the manifest and the protocol, the `docs/handoff/2026-11-02-plugin-*.md` notes describe what came later (such as `components`), `docs/handoff/2026-11-03-plugin-scene-content.md` describes 3D scenes and notices, `docs/handoff/2026-11-03-plugin-scene-materials.md` describes materials in WGSL, lights, render queues, and outlines, and `docs/handoff/2026-11-03-plugin-vrm.md` describes the VRM plugin and components that take a model file.

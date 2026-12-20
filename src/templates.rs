//! Templates of projects (spec features/templates/templates.md,
//! templates/R1–R8): checking a zip, the list of added templates and making
//! a project from one. Only the window adds a template; an agent cannot.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::project_fs::ProjectFs;

pub const MANIFEST: &str = "boxmybot-template.yaml";
const ZIP_LIMIT: u64 = 50 * 1024 * 1024;
const FILE_LIMIT: u64 = 100 * 1024 * 1024;
const TOTAL_LIMIT: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: semver::Version,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub settings: Settings,
}

/// Settings of a new project; never passwords or values (`templates/R6`).
/// Unknown keys such as `password` make the manifest invalid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Exceptions in the format of `projects.yaml` and names of sets.
    pub network: Vec<String>,
    #[cfg(feature = "mcp")]
    pub remote_servers: Vec<TemplateServer>,
    pub packages: Vec<String>,
    pub secrets: Vec<SecretName>,
    pub agent_notes: Option<String>,
}

impl Settings {
    pub fn is_empty(&self) -> bool {
        #[cfg(feature = "mcp")]
        let servers = self.remote_servers.is_empty();
        #[cfg(not(feature = "mcp"))]
        let servers = true;
        self.network.is_empty()
            && servers
            && self.packages.is_empty()
            && self.secrets.is_empty()
            && self.agent_notes.is_none()
    }
}

/// A remote server without a password and without an id.
#[cfg(feature = "mcp")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateServer {
    pub name: String,
    pub protocol: crate::remote::Protocol,
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    pub username: String,
    #[serde(default)]
    pub auth: crate::remote::Auth,
    pub remote_dir: String,
    #[serde(default)]
    pub permission: crate::remote::Access,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretName {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

/// What the window shows before adding (`templates/R2`, `templates/R3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub manifest: Manifest,
    pub license_text: Option<String>,
    pub prompt_text: Option<String>,
    /// Files under `files/` protected by `projects/R16`; made only when the
    /// user confirms them.
    pub protected: Vec<String>,
    pub files: usize,
    pub bytes: u64,
}

/// A path inside the zip as parts; `..`, absolute paths and odd parts are
/// refused.
fn parts(name: &str) -> Result<Vec<String>, String> {
    if name.starts_with('/') || name.starts_with('\\') || name.contains(':') {
        return Err(crate::i18n::tr_args(
            "template-outside",
            &[("name", name.to_owned().into())],
        ));
    }
    let mut out = Vec::new();
    for part in name.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                return Err(crate::i18n::tr_args(
                    "template-outside",
                    &[("name", name.to_owned().into())],
                ));
            }
            p => out.push(p.to_owned()),
        }
    }
    Ok(out)
}

fn text_of(zip: &mut zip::ZipArchive<std::fs::File>, path: &str) -> Result<String, String> {
    let mut file = zip.by_name(path).map_err(|_| {
        crate::i18n::tr_args("template-missing-file", &[("name", path.to_owned().into())])
    })?;
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|_| {
        crate::i18n::tr_args("template-not-utf8", &[("name", path.to_owned().into())])
    })?;
    Ok(text)
}

/// Checks a zip and reads what the window shows (`templates/R2`).
pub fn inspect(path: &Path) -> Result<Preview, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > ZIP_LIMIT {
        return Err(crate::i18n::tr("template-too-big"));
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| crate::i18n::tr("template-bad-zip"))?;
    let mut protected = Vec::new();
    let (mut files, mut total) = (0usize, 0u64);
    for i in 0..zip.len() {
        let entry = zip
            .by_index(i)
            .map_err(|_| crate::i18n::tr("template-bad-zip"))?;
        let name = entry
            .name()
            .map_err(|_| crate::i18n::tr("template-bad-zip"))?
            .to_string();
        let p = parts(&name)?;
        if entry.is_symlink() {
            return Err(crate::i18n::tr_args(
                "template-link",
                &[("name", name.clone().into())],
            ));
        }
        if entry.size() > FILE_LIMIT {
            return Err(crate::i18n::tr_args(
                "template-file-too-big",
                &[("name", name.clone().into())],
            ));
        }
        total += entry.size();
        if total > TOTAL_LIMIT {
            return Err(crate::i18n::tr("template-unpacked-too-big"));
        }
        if p.first().map(String::as_str) == Some("files") && p.len() > 1 {
            let inner = &p[1..];
            if inner.iter().any(|c| c.eq_ignore_ascii_case(".git")) {
                return Err(crate::i18n::tr("template-git"));
            }
            if entry.is_file() {
                files += 1;
                if crate::protected::by_name(inner) {
                    protected.push(inner.join("/"));
                }
            }
        }
    }
    let manifest_text =
        text_of(&mut zip, MANIFEST).map_err(|_| crate::i18n::tr("template-not-template"))?;
    let manifest: Manifest = serde_yaml_ng::from_str(&manifest_text).map_err(|e| {
        let detail = e.to_string();
        // Only names of secrets, never passwords or values (`templates/R6`).
        if detail.starts_with("settings") && detail.contains("unknown field") {
            crate::i18n::tr("template-secret-value")
        } else {
            crate::i18n::tr_args("template-bad-manifest", &[("detail", detail.into())])
        }
    })?;
    let id_ok = !manifest.id.is_empty()
        && manifest
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !id_ok {
        return Err(crate::i18n::tr("template-bad-id"));
    }
    for secret in &manifest.settings.secrets {
        crate::secrets::check_name(&secret.name).map_err(|e| format!("{}: {e}", secret.name))?;
    }
    for package in &manifest.settings.packages {
        #[cfg(feature = "mcp")]
        crate::linux::check_package(package)?;
        #[cfg(not(feature = "mcp"))]
        let _ = package;
    }
    let license_text = match &manifest.license {
        Some(p) => Some(text_of(&mut zip, &parts(p)?.join("/"))?),
        None => None,
    };
    let prompt_text = match &manifest.prompt {
        Some(p) => Some(text_of(&mut zip, &parts(p)?.join("/"))?),
        None => None,
    };
    Ok(Preview {
        manifest,
        license_text,
        prompt_text,
        protected,
        files,
        bytes: total,
    })
}

/// A lower or equal version than the added one (`templates/R5`, U-66).
pub fn not_newer(version: &semver::Version, added: &semver::Version) -> String {
    crate::i18n::tr_args(
        "template-older",
        &[
            ("version", version.to_string().into()),
            ("added", added.to_string().into()),
        ],
    )
}

/// `templates.yaml`: one entry per id, the newest version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: semver::Version,
    #[serde(default)]
    pub license_text: Option<String>,
    #[serde(default)]
    pub license_accepted_at: Option<u64>,
    #[serde(default)]
    pub protected_paths_confirmed: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplatesFile {
    #[serde(default)]
    templates: Vec<ProjectTemplate>,
}

/// Templates in the data of the app.
pub struct Templates {
    pub dir: PathBuf,
}

impl Templates {
    fn list_path(&self) -> PathBuf {
        self.dir.join("templates.yaml")
    }

    pub fn zip_path(&self, id: &str, version: &semver::Version) -> PathBuf {
        self.dir
            .join("templates")
            .join(id)
            .join(format!("{version}.zip"))
    }

    pub fn list(&self) -> Result<Vec<ProjectTemplate>, String> {
        if !self.list_path().exists() {
            return Ok(Vec::new());
        }
        let file: TemplatesFile = crate::store::read_yaml(&self.list_path())?;
        Ok(file.templates)
    }

    /// A template from the settings backup, with its consents
    /// (`templates/R4`); a newer one already added stays.
    pub fn restore(&self, template: ProjectTemplate, zip: &[u8]) -> Result<(), String> {
        let mut list = self.list()?;
        if list
            .iter()
            .any(|t| t.id == template.id && t.version >= template.version)
        {
            return Ok(());
        }
        let path = self.zip_path(&template.id, &template.version);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, zip).map_err(|e| e.to_string())?;
        list.retain(|t| t.id != template.id);
        list.push(template);
        self.save(list)
    }

    fn save(&self, templates: Vec<ProjectTemplate>) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        crate::store::write_yaml(&self.list_path(), &TemplatesFile { templates })
    }

    pub fn find(&self, id: &str) -> Result<ProjectTemplate, String> {
        self.list()?
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(|| format!("unknown template \"{id}\"; list_templates lists them"))
    }

    /// Whether adding needs a new agreement with the license (`templates/R5`).
    pub fn needs_agreement(&self, preview: &Preview) -> bool {
        let Some(text) = &preview.license_text else {
            return false;
        };
        let known = self
            .list()
            .ok()
            .and_then(|l| l.into_iter().find(|t| t.id == preview.manifest.id));
        known.is_none_or(|t| {
            t.license_text.as_deref() != Some(text) || t.license_accepted_at.is_none()
        })
    }

    /// Adds after the user's decision in the window. A lower or equal
    /// version is refused (`templates/R5`).
    pub fn add(
        &self,
        zip: &Path,
        agreed: bool,
        confirmed_protected: Vec<String>,
        now: u64,
    ) -> Result<ProjectTemplate, String> {
        let preview = inspect(zip)?;
        let m = &preview.manifest;
        let mut list = self.list()?;
        let previous = list.iter().find(|t| t.id == m.id).cloned();
        if let Some(old) = &previous
            && old.version >= m.version
        {
            return Err(not_newer(&m.version, &old.version));
        }
        let needs = self.needs_agreement(&preview);
        if needs && !agreed {
            return Err(crate::i18n::tr("template-agree-first"));
        }
        let target = self.zip_path(&m.id, &m.version);
        std::fs::create_dir_all(target.parent().expect("has a parent"))
            .map_err(|e| e.to_string())?;
        std::fs::copy(zip, &target).map_err(|e| e.to_string())?;
        let accepted_at = match (&preview.license_text, needs) {
            (None, _) => None,
            (Some(_), true) => Some(now),
            (Some(_), false) => previous.as_ref().and_then(|p| p.license_accepted_at),
        };
        let entry = ProjectTemplate {
            id: m.id.clone(),
            name: m.name.clone(),
            description: m.description.clone(),
            author: m.author.clone(),
            version: m.version.clone(),
            license_text: preview.license_text.clone(),
            license_accepted_at: accepted_at,
            protected_paths_confirmed: confirmed_protected
                .into_iter()
                .filter(|p| preview.protected.contains(p))
                .collect(),
        };
        list.retain(|t| t.id != m.id);
        list.push(entry.clone());
        list.sort_by(|a, b| a.name.cmp(&b.name));
        self.save(list)?;
        Ok(entry)
    }

    /// Removes from the list; projects stay (`templates/R8`).
    pub fn remove(&self, id: &str) -> Result<(), String> {
        let mut list = self.list()?;
        list.retain(|t| t.id != id);
        self.save(list)?;
        let _ = std::fs::remove_dir_all(self.dir.join("templates").join(id));
        Ok(())
    }

    /// The prompt with the notes for the agent (`templates/R7`).
    pub fn prompt(&self, id: &str) -> Result<String, String> {
        let t = self.find(id)?;
        let preview = inspect(&self.zip_path(&t.id, &t.version))?;
        let mut text = preview.prompt_text.unwrap_or_default();
        if let Some(notes) = &preview.manifest.settings.agent_notes {
            text.push_str("\n\n");
            text.push_str(notes);
        }
        Ok(text)
    }

    /// Copies `files/` and the license into an empty new project folder.
    /// Protected files only when the user confirmed them (`templates/R2`).
    pub fn unpack(
        &self,
        id: &str,
        project: &ProjectFs,
    ) -> Result<(ProjectTemplate, Settings), String> {
        let t = self.find(id)?;
        let path = self.zip_path(&t.id, &t.version);
        let preview = inspect(&path)?;
        let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let p = parts(&entry.name().map_err(|e| e.to_string())?)?;
            if p.first().map(String::as_str) != Some("files") || p.len() < 2 || !entry.is_file() {
                continue;
            }
            let inner = p[1..].join("/");
            if crate::protected::by_name(&p[1..]) && !t.protected_paths_confirmed.contains(&inner) {
                continue;
            }
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            write_with_dirs(project, &inner, &bytes)?;
        }
        if let Some(license) = &preview.license_text {
            project
                .write("TEMPLATE-LICENSE", license.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        Ok((t, preview.manifest.settings))
    }
}

fn write_with_dirs(project: &ProjectFs, path: &str, bytes: &[u8]) -> Result<(), String> {
    let mut built = String::new();
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    for folder in folders {
        if !built.is_empty() {
            built.push('/');
        }
        built.push_str(folder);
        if project.metadata(&built, false).is_err() {
            project.create_dir(&built).map_err(|e| e.to_string())?;
        }
    }
    project.write(path, bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    pub fn make_zip(dir: &Path, name: &str, manifest: &str, files: &[(&str, &str)]) -> PathBuf {
        let path = dir.join(name);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(MANIFEST, options).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();
        for (path, text) in files {
            zip.start_file(*path, options).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    pub fn manifest(version: &str, license: bool) -> String {
        format!(
            "id: web\nname: Web\ndescription: Simple web\nauthor: NaseApka\nversion: {version}\n{}prompt: PROMPT.md\nsettings:\n  network: [\"https://cdn.example.com\"]\n  secrets:\n    - name: API_KEY\n      description: key\n  agent_notes: Use plain HTML.\n",
            if license { "license: LICENSE\n" } else { "" }
        )
    }

    /// The example of the user documentation can be added as it is
    /// (`documentation/R10`).
    #[test]
    fn example_in_the_documentation_is_a_valid_template() {
        let doc = include_str!("../doc/boxmybot/cs/project-templates.md");
        let block = |heading: &str| {
            let start = doc.find(heading).unwrap() + heading.len();
            let body = &doc[start..];
            let body = &body[body.find("```").unwrap()..];
            let body = &body[body.find('\n').unwrap() + 1..];
            body[..body.find("```").unwrap()].to_owned()
        };
        let manifest = block("`boxmybot-template.yaml`:\n");
        let files = [
            ("LICENSE", "MIT".to_owned()),
            ("PROMPT.md", block("`PROMPT.md`:\n")),
            ("files/app.py", block("`files/app.py`:\n")),
            (
                "files/requirements.txt",
                block("`files/requirements.txt`:\n"),
            ),
        ];
        let dir = tempfile::tempdir().unwrap();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let zip = make_zip(dir.path(), "example.zip", &manifest, &files);
        let preview = inspect(&zip).unwrap();
        assert_eq!(preview.manifest.id, "web-v-pythonu");
        assert!(preview.prompt_text.unwrap().contains("Flask"));
        for item in &preview.manifest.settings.network {
            crate::templates_ui::parse_exception(item).unwrap();
        }
    }

    /// The zips for manual testing (scripts/make_template_fixtures.py) are
    /// up to date and the app sees them as their names say.
    #[test]
    fn fixture_zips_are_valid_or_refused_as_named() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/templates");
        let fresh = tempfile::tempdir().unwrap();
        let made = std::process::Command::new("python3")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/make_template_fixtures.py"))
            .arg(fresh.path())
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&fixtures).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            assert_eq!(
                std::fs::read(&path).unwrap(),
                std::fs::read(fresh.path().join(&name)).unwrap(),
                "{name} is out of date: make template-fixtures"
            );
            let result = inspect(&path);
            if name.starts_with("valid-") {
                assert_eq!(result.unwrap().manifest.id, "web-v-pythonu", "{name}");
            } else {
                assert!(result.is_err(), "{name}");
            }
            names.push(name);
        }
        assert_eq!(names.len(), 6, "{names:?}");
    }

    fn standard(dir: &Path, version: &str, license_text: &str) -> PathBuf {
        make_zip(
            dir,
            &format!("web-{version}.zip"),
            &manifest(version, true),
            &[
                ("LICENSE", license_text),
                ("PROMPT.md", "This is a web."),
                ("files/index.html", "<h1>Hi</h1>"),
                ("files/css/site.css", "body{}"),
                ("files/.vscode/tasks.json", "{}"),
            ],
        )
    }

    #[test]
    fn bad_zips_are_refused_with_a_reason() {
        // Criterion 2, in Czech with advice (U-66).
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let outside = make_zip(
            dir.path(),
            "a.zip",
            &manifest("1.0.0", false),
            &[("files/../evil", "x")],
        );
        assert!(inspect(&outside).unwrap_err().contains("mimo svou složku"));
        let password =
            manifest("1.0.0", false).replace("agent_notes", "password: x\n  agent_notes");
        let with_password = make_zip(dir.path(), "b.zip", &password, &[]);
        assert!(
            inspect(&with_password)
                .unwrap_err()
                .contains("jen jména tajemství")
        );
        let no_manifest = dir.path().join("c.zip");
        {
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&no_manifest).unwrap());
            zip.start_file("files/x", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.finish().unwrap();
        }
        assert!(inspect(&no_manifest).unwrap_err().contains("není šablona"));
        let git = make_zip(
            dir.path(),
            "d.zip",
            &manifest("1.0.0", false),
            &[("files/.git/HEAD", "x")],
        );
        assert!(inspect(&git).unwrap_err().contains(".git"));
        std::fs::write(dir.path().join("e.zip"), b"not a zip").unwrap();
        assert!(
            inspect(&dir.path().join("e.zip"))
                .unwrap_err()
                .contains("Stáhněte ho znovu")
        );
    }

    #[test]
    fn license_agreement_and_versions() {
        // Criterion 5.
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        let v1 = standard(dir.path(), "1.0.0", "Only for course graduates.");
        assert!(t.add(&v1, false, vec![], 1).is_err());
        let added = t.add(&v1, true, vec![], 1).unwrap();
        assert_eq!(added.license_accepted_at, Some(1));
        assert!(
            t.add(&v1, true, vec![], 2)
                .unwrap_err()
                .contains("není novější")
        );
        let v2 = standard(dir.path(), "1.1.0", "Only for course graduates.");
        assert!(!t.needs_agreement(&inspect(&v2).unwrap()));
        let added = t.add(&v2, false, vec![], 3).unwrap();
        assert_eq!(added.license_accepted_at, Some(1));
        let v3 = standard(dir.path(), "2.0.0", "New terms.");
        assert!(t.add(&v3, false, vec![], 4).is_err());
        t.add(&v3, true, vec![], 4).unwrap();
        assert_eq!(t.list().unwrap().len(), 1);
        assert_eq!(t.find("web").unwrap().version.to_string(), "2.0.0");
    }

    #[test]
    fn unpack_makes_files_and_license_and_skips_unconfirmed_protected() {
        // Criterion 3 (files and license) and templates/R2.
        let dir = tempfile::tempdir().unwrap();
        let t = Templates {
            dir: dir.path().join("data"),
        };
        let zip = standard(dir.path(), "1.0.0", "Terms.");
        let preview = inspect(&zip).unwrap();
        assert_eq!(preview.protected, [".vscode/tasks.json"]);
        t.add(&zip, true, vec![], 1).unwrap();
        let folder = dir.path().join("project");
        std::fs::create_dir_all(&folder).unwrap();
        let fs = ProjectFs::open(&folder).unwrap();
        let (_, settings) = t.unpack("web", &fs).unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.join("index.html")).unwrap(),
            "<h1>Hi</h1>"
        );
        assert!(folder.join("css/site.css").exists());
        assert_eq!(
            std::fs::read_to_string(folder.join("TEMPLATE-LICENSE")).unwrap(),
            "Terms."
        );
        assert!(!folder.join(".vscode").exists());
        assert_eq!(settings.secrets[0].name, "API_KEY");
        // Criterion 6: the prompt by the id.
        let prompt = t.prompt("web").unwrap();
        assert!(prompt.contains("This is a web.") && prompt.contains("plain HTML"));
        t.remove("web").unwrap();
        assert!(t.prompt("web").is_err());
        assert!(folder.join("index.html").exists());
    }
}

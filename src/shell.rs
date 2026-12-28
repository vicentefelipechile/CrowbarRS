//! OptionsUserControl file associations (Win32Api.CreateFileAssociation /
//! DeleteFileAssociation / FileAssociationIsAlreadyAssigned) for
//! .vpk/.gma/.fpx/.mdl/.qc under HKCU\Software\Classes.
//!
//! Registry writes use `reg.exe add/delete` on Windows (with
//! `CROWBARRS_REG` / `--reg` override for tests).

use crate::settings::Settings;
use anyhow::{bail, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy)]
pub struct AssocSpec {
    pub ext: &'static str,
    pub class_name: &'static str,
    pub description: &'static str,
}

pub const ASSOC_SPECS: [AssocSpec; 5] = [
    AssocSpec {
        ext: "vpk",
        class_name: "vpkFile",
        description: "VPK File",
    },
    AssocSpec {
        ext: "gma",
        class_name: "gmaFile",
        description: "GMA File",
    },
    AssocSpec {
        ext: "fpx",
        class_name: "fpxFile",
        description: "FPX File",
    },
    AssocSpec {
        ext: "mdl",
        class_name: "mdlFile",
        description: "MDL File",
    },
    AssocSpec {
        ext: "qc",
        class_name: "qcFile",
        description: "QC File",
    },
];

pub fn desired_association(settings: &Settings, ext: &str) -> bool {
    match ext {
        "vpk" => settings.opt_auto_vpk,
        "gma" => settings.opt_auto_gma,
        "fpx" => settings.opt_auto_fpx,
        "mdl" => settings.opt_auto_mdl,
        "qc" => settings.opt_auto_qc,
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegOp {
    Add {
        key: String,
        value: String,
        data: String,
    },
    DeleteKey {
        key: String,
    },
}

impl RegOp {
    pub fn to_reg_args(&self) -> Vec<String> {
        match self {
            RegOp::Add { key, value, data } => vec![
                "add".to_string(),
                key.clone(),
                value.clone(),
                "/t".to_string(),
                "REG_SZ".to_string(),
                "/d".to_string(),
                data.clone(),
                "/f".to_string(),
            ],
            RegOp::DeleteKey { key } => {
                vec!["delete".to_string(), key.clone(), "/f".to_string()]
            }
        }
    }

    pub fn display_line(&self) -> String {
        format!("reg {}", self.to_reg_args().join(" "))
    }
}

fn class_key(class_name: &str, suffix: &str) -> String {
    if suffix.is_empty() {
        format!("HKCU\\Software\\Classes\\{}", class_name)
    } else {
        format!("HKCU\\Software\\Classes\\{}\\{}", class_name, suffix)
    }
}

pub fn create_association_ops(ext: &str, class_name: &str, description: &str, exe: &str) -> Vec<RegOp> {
    let mk = |key: String, data: String| RegOp::Add {
        key,
        value: "/ve".to_string(),
        data,
    };
    vec![
        mk(format!("HKCU\\Software\\Classes\\.{}", ext), class_name.to_string()),
        mk(class_key(class_name, ""), description.to_string()),
        mk(class_key(class_name, "DefaultIcon"), format!("{},0", exe)),
        mk(class_key(class_name, "Shell"), "Open".to_string()),
        mk(
            class_key(class_name, "Shell\\Open\\Command"),
            format!("{} \"%1\"", exe),
        ),
    ]
}

/// Win32Api.DeleteFileAssociation deletes in this order.
pub fn delete_association_ops(ext: &str, class_name: &str) -> Vec<RegOp> {
    let del = |key: String| RegOp::DeleteKey { key };
    vec![
        del(class_key(class_name, "Shell\\Open\\Command")),
        del(class_key(class_name, "Shell\\Open")),
        del(class_key(class_name, "Shell")),
        del(class_key(class_name, "DefaultIcon")),
        del(class_key(class_name, "")),
        del(format!("HKCU\\Software\\Classes\\.{}", ext)),
    ]
}

/// Build the registry operations to reconcile HKCU associations with
/// the AutoOpen checkboxes. `assigned` reports whether each extension's
/// Open command currently equals `<exe> "%1"`.
pub fn build_assoc_plan(
    settings: &Settings,
    exe: &str,
    assigned: &HashMap<String, bool>,
) -> Vec<RegOp> {
    let mut ops = Vec::new();
    for spec in ASSOC_SPECS {
        let desired = desired_association(settings, spec.ext);
        let is_ours = *assigned.get(spec.ext).unwrap_or(&false);
        if desired && !is_ours {
            ops.extend(create_association_ops(
                spec.ext,
                spec.class_name,
                spec.description,
                exe,
            ));
        } else if !desired && is_ours {
            ops.extend(delete_association_ops(spec.ext, spec.class_name));
        }
    }
    ops
}

fn reg_tool(reg_exe: Option<&Path>) -> PathBuf {
    reg_exe
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| crate::tools::find_tool("CROWBARRS_REG", &["reg", "reg.exe"]))
}

/// Win32Api.FileAssociationIsAlreadyAssigned: query
/// HKCU\Software\Classes\<class>\Shell\Open\Command default value and
/// compare with `<exe> "%1"`.
pub fn file_association_is_assigned(
    ext: &str,
    class_name: &str,
    exe: &str,
    reg_exe: Option<&Path>,
) -> bool {
    let _ = ext;
    let key = class_key(class_name, "Shell\\Open\\Command");
    let tool = reg_tool(reg_exe);
    let Ok(out) = Command::new(&tool)
        .args(["query", &key, "/ve"])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let want = format!("{} \"%1\"", exe);
    text.lines().any(|l| {
        if let Some(pos) = l.find("REG_SZ") {
            l[pos + "REG_SZ".len()..].trim() == want
        } else {
            false
        }
    })
}

/// Apply registry operations using `reg.exe` (or a test double).
pub fn apply_reg_ops(ops: &[RegOp], reg_exe: Option<&Path>) -> Result<()> {
    let tool = reg_tool(reg_exe);
    for op in ops {
        let out = Command::new(&tool)
            .args(op.to_reg_args())
            .output()
            .map_err(|e| anyhow::anyhow!("could not run {}: {}", tool.display(), e))?;
        if !out.status.success() {
            bail!(
                "{} failed with {}: {}",
                op.display_line(),
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
    }
    Ok(())
}

/// Reconcile all five file associations (ApplyAllAutoOpenOptions).
pub fn apply_file_associations(
    settings: &Settings,
    exe: &str,
    reg_exe: Option<&Path>,
) -> Result<Vec<RegOp>> {
    let mut assigned = HashMap::new();
    for spec in ASSOC_SPECS {
        assigned.insert(
            spec.ext.to_string(),
            file_association_is_assigned(spec.ext, spec.class_name, exe, reg_exe),
        );
    }
    let ops = build_assoc_plan(settings, exe, &assigned);
    apply_reg_ops(&ops, reg_exe)?;
    Ok(ops)
}

/// Plan only (no registry writes); still queries current assignment if
/// `reg_exe` is provided/available.
pub fn plan_file_associations(
    settings: &Settings,
    exe: &str,
    reg_exe: Option<&Path>,
) -> Vec<RegOp> {
    let mut assigned = HashMap::new();
    for spec in ASSOC_SPECS {
        assigned.insert(
            spec.ext.to_string(),
            file_association_is_assigned(spec.ext, spec.class_name, exe, reg_exe),
        );
    }
    build_assoc_plan(settings, exe, &assigned)
}

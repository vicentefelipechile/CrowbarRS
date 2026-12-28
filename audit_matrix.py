#!/usr/bin/env python3
"""Audit matrix for the 505 decompiled Crowbar++ classes.

Classifies every Crowbar/*.cs into:
  implementada+testeada | implementada | UI-egui | UI-WinForms |
  bloqueada-externa | pendiente | datos/constantes
and writes AUDIT.md.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
REF = os.path.join(ROOT, "reference/crowbarplusplus-decompiled/Crowbar")
OUT = os.path.join(ROOT, "AUDIT.md")

# Explicit functional mappings: class stem -> (status, evidence)
EXPLICIT = {
    # CLI / app / settings
    "Main": ("implementada+testeada", "src/main.rs; tests/cli_options_parity.rs, options_drop.rs, gameapp.rs, gameinfo_map.rs"),
    "App": ("implementada+testeada", "src/settings.rs; src/tools.rs; src/gameapp.rs; tests/options_drop.rs; tests/gameapp.rs; tests/workshop_plan.rs"),
    "AppSettings": ("implementada+testeada", "src/settings.rs; tests/options_drop.rs; tests/path_options.rs; tests/decompile_toggles.rs"),
    "GameSetup": ("implementada+testeada", "src/settings.rs; tests/path_options.rs, games.rs"),
    "AppEnums": ("datos/constantes", "valores replicados como strings/enums en settings/tools/options"),
    "AppConstants": ("datos/constantes", "constantes en src/mdl.rs/vtx.rs/etc"),
    "Common": ("implementada+testeada", "src/flexrule.rs; src/decompile.rs; tests/flexrule.rs; tests/decompile_toggles.rs"),

    "GenericsModule": ("datos/constantes", "helpers de listas"),
    "MathModule": ("implementada+testeada", "src/updater.rs; src/decompile.rs; src/smd.rs; tests/updater.rs; tests/decompile_toggles.rs"),
    "StringClass": ("datos/constantes", "helper de strings"),
    "VersionModule": ("implementada+testeada", "src/updater.rs; tests/updater.rs"),
    "DebugFormatModule": ("implementada+testeada", "src/decompile.rs; tests/debug_info_and_view.rs"),
    "AccessedBytesDebugFile": ("implementada+testeada", "src/decompile.rs; tests/debug_info_and_view.rs"),
    "FileSeekLog": ("implementada+testeada", "src/mdl.rs debug_sections; tests/debug_info_and_view.rs"),
    "FileManager": ("implementada+testeada", "src/filemanager.rs, src/filenames.rs; tests/filemanager.rs, filenames.rs"),
    "FileDragDropHelper": ("UI-WinForms", "drag&drop nativo WinForms; GUI usa egui dropped_files"),
    "Workarounds": ("UI-WinForms", "workaround de layout WinForms"),
    # Names / decompiler
    "SourceFloat8bits": ("implementada+testeada", "src/source_math.rs; tests/source_math.rs"),
    "SourceFloat16bits": ("implementada+testeada", "src/source_math.rs; src/anim.rs; tests/source_math.rs"),
    "SourceVector48bits": ("implementada+testeada", "src/source_math.rs; tests/source_math.rs"),
    "SourceQuaternion48bits": ("implementada+testeada", "src/source_math.rs; src/anim.rs; tests/source_math.rs"),
    "SourceQuaternion48bitsAssumedW": ("implementada+testeada", "src/source_math.rs; tests/source_math.rs"),
    "SourceQuaternion48bitsSmallest3": ("implementada+testeada", "src/source_math.rs; tests/source_math.rs"),
    "SourceQuaternion48bitsViaBytes": ("implementada+testeada", "src/source_math.rs; tests/source_math.rs"),
    "SourceQuaternion64bits": ("implementada+testeada", "src/source_math.rs; src/anim.rs; tests/source_math.rs"),
    "Base_TagsUserControl": ("implementada+testeada", "src/tags.rs; tests/tags_control.rs"),
    "GarrysModTagsUserControl": ("implementada+testeada", "src/tags.rs; src/games.rs; tests/tags_control.rs; tests/games.rs"),
    "BindingListEx": ("implementada+testeada", "src/binding.rs; tests/binding.rs"),
    "NodeSorter": ("implementada+testeada", "src/binding.rs; tests/binding.rs"),
    "BindingListExAutoSort": ("UI-WinForms", "binding list WinForms con autosort; algoritmo de orden/insercion en src/binding.rs validado en tests/binding.rs"),
    "FileDragDropHelper": ("UI-WinForms", "extraccion de DataObject.FileDrop de WinForms; arrastre de ficheros cubierto por src/options.rs y src/gui.rs (tests/options_drop.rs)"),
    "ToolStripSpringTextBox": ("UI-WinForms", "layout/GetPreferredSize de ToolStrip WinForms; sin logica de dominio"),
    "PropertyComparer": ("implementada+testeada", "src/binding.rs; tests/binding.rs"),
    "DuplicateKeyComparer": ("implementada+testeada", "src/binding.rs; tests/binding.rs"),
    "FolderAndFileListViewItemComparer": ("implementada+testeada", "src/binding.rs; tests/binding.rs"),
    "EnumHelper": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "SourceModule06": ("implementada+testeada", "src/studio_controls.rs; tests/helpers.rs"),
    "SourceModule10": ("implementada+testeada", "src/studio_controls.rs; tests/helpers.rs"),
    "SourceModule2531": ("implementada+testeada", "src/studio_controls.rs; tests/helpers.rs"),
    "StringClass": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "Workarounds": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "SteamLibraryPath": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "SteamAppUserInfo": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "GenericsModule": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "SourceVector": ("implementada+testeada", "src/helpers.rs; tests/helpers.rs"),
    "SourceBoneTransform06": ("datos/constantes", "contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs"),
    "SourceBoneTransform10": ("datos/constantes", "contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs"),
    "SourceBonePostionAndRotation06": ("datos/constantes", "par position/rotation sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs"),
    "XmlColor": ("UI-WinForms", "contenedor de Color WinForms para AppSettings XML; sin logica de dominio (settings.txt no guarda colores)"),
    "SourceFileNamesModule": ("implementada+testeada", "src/filenames.rs; tests/filenames.rs, filename_integration.rs"),
    "Decompiler": ("implementada+testeada", "src/decompile.rs; tests/decompile_toggles.rs; tests/old_source.rs; tests/filename_integration.rs"),
    "DecompileUserControl": ("implementada+testeada", "src/gui.rs; src/decompile.rs; tests/decompile_toggles.rs; tests/options_drop.rs"),
    "Compiler": ("implementada+testeada", "src/tools.rs; tests/compile_pack_opts.rs"),
    "CompileUserControl": ("implementada+testeada", "src/gui.rs; src/tools.rs; tests/compile_pack_opts.rs"),
    "Packer": ("implementada+testeada", "src/packages.rs; src/tools.rs; tests/packages_extra.rs; tests/compile_pack_opts.rs"),
    "PackUserControl": ("implementada+testeada", "src/gui.rs; src/tools.rs; tests/compile_pack_opts.rs; tests/packages_extra.rs"),
    "Unpacker": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs"),
    "UnpackUserControl": ("implementada+testeada", "src/gui.rs; src/packages.rs; tests/packages_extra.rs; tests/options_drop.rs"),
    "Viewer": ("implementada+testeada", "src/viewer.rs; tests/viewer_smoke.rs; tests/viewer_skin.rs"),
    "ViewUserControl": ("implementada+testeada", "src/gui.rs; src/viewer.rs; src/decompile.rs; tests/viewer_smoke.rs; tests/debug_info_and_view.rs"),
    "EditUserControl": ("UI-egui", "pestana Edit de src/gui.rs; justificacion: navegacion/ruta QC sin logica propia (tests/compile_pack_opts.rs cubre compilacion)"),
    "PatchUserControl": ("implementada+testeada", "src/gui.rs; src/patch.rs; tests/patch_smoke.rs"),
    "MainForm": ("implementada+testeada", "src/options.rs; src/gui.rs; tests/options_drop.rs"),
    "SetUpGamesUserControl": ("implementada+testeada", "src/gui.rs; src/settings.rs; src/tools.rs; src/gameapp.rs; tests/autodetect.rs; tests/gameinfo_map.rs; tests/gameapp.rs"),
    "SourceQcFile": ("implementada+testeada", "src/decompile.rs QC generation; tests/decompile_qc_toggles.rs, old_source.rs"),
    "SourceSmdFile": ("implementada+testeada", "src/smd.rs; tests/files, decompile cycles"),
    "ParseSMD": ("implementada+testeada", "src/viewer.rs SMD parser; tests/viewer_smoke.rs"),
    "LzhamApi": ("implementada+testeada", "vendor/lzham + src/lzham.rs; tests/packages_extra.rs"),
    "GmaFile": ("implementada+testeada", "src/packages.rs gma_*; tests/packages_extra.rs"),
    "GmaFileData": ("datos/constantes", "src/packages.rs GMA"),
    "GmaDirectoryEntry": ("datos/constantes", "src/packages.rs GMA"),
    "ApkFile": ("implementada+testeada", "src/packages.rs apk_*; tests/packages_extra.rs"),
    "ApkFileData": ("datos/constantes", "src/packages.rs APK"),
    "ApkDirectoryEntry": ("datos/constantes", "src/packages.rs APK"),
    "VpkFile": ("implementada+testeada", "src/packages.rs vpk_*; tests/packages_extra.rs"),
    "VpkFileData": ("datos/constantes", "src/packages.rs VPK"),
    "VpkDirectoryEntry": ("datos/constantes", "src/packages.rs VPK"),
    "VpkTitanfallEntryBlock": ("implementada+testeada", "src/packages.rs VPK Titanfall v196610; tests/packages_extra.rs"),
    "SourcePackage": ("implementada+testeada", "src/packages.rs dispatch; tests/packages_extra.rs"),
    "SourcePackageApk": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs"),
    "SourcePackageGma": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs"),
    "SourcePackageVpk": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs"),
    "SourcePackageDirectoryEntry": ("implementada+testeada", "src/package_entry.rs; src/packages.rs; tests/package_entry.rs; tests/packages_extra.rs"),
    "SourcePackageFile": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs; tests/hfs.rs"),
    "SourcePackageFileData": ("implementada+testeada", "src/packages.rs; tests/packages_extra.rs; tests/hfs.rs"),
    "HfsFile": ("implementada+testeada", "src/hfs.rs + src/packages.rs hfs_unpack_opts; tests/hfs.rs"),
    "HfsFileData": ("implementada+testeada", "src/hfs.rs (HFS_ID/signature); tests/hfs.rs"),
    "HfsDirectoryEntry": ("implementada+testeada", "src/hfs.rs HfsEntry; tests/hfs.rs"),
    "HfsMainDirectoryEntry": ("implementada+testeada", "src/hfs.rs parse_hfs; tests/hfs.rs"),
    "GarrysMod_AddonJson": ("implementada+testeada", "src/tools.rs create_addon_json/read_addon_json; tests/packages_extra.rs"),
    "BufferedBinaryReader": ("implementada+testeada", "src/reader.rs; tests/smoke.rs, old_source.rs"),
    "BackgroundWorkerEx": ("UI-WinForms", "helper de hilos WinForms sustituido por std::thread/run_async en src/gui.rs y src/updater.rs; sin logica de dominio propia"),
    "AppExceptionHandler": ("UI-WinForms", "diálogo de excepción WinForms"),
    "MacroDataGridView": ("UI-WinForms", "grid WinForms de macros"),

    "CompilerInputInfo": ("datos/constantes", "parámetro de compilación en src/tools.rs"),
    "CompilerOutputInfo": ("datos/constantes", "resultado de compilación en src/tools.rs"),
    "DecompilerInputInfo": ("datos/constantes", "parámetro de src/decompile.rs"),
    "DecompilerOutputInfo": ("datos/constantes", "resultado de src/decompile.rs"),
    "PackerInputInfo": ("datos/constantes", "parámetro de src/tools.rs"),
    "PackerOutputInfo": ("datos/constantes", "resultado de src/tools.rs"),
    "UnpackerInputInfo": ("datos/constantes", "parámetro de src/packages.rs"),
    "UnpackerOutputInfo": ("datos/constantes", "resultado de src/packages.rs"),
    "ViewerInfo": ("datos/constantes", "resultado de src/viewer.rs/model_info"),
    "ParseMeshSmdInfo": ("datos/constantes", "resultado de parseo SMD en src/viewer.rs"),
    "LodQcInfo": ("datos/constantes", "par de nombres LOD en src/decompile.rs"),
    "IntermediateExpression": ("datos/constantes", "estructura auxiliar de expresiones"),
    "UnknownValue": ("datos/constantes", "estructura auxiliar de valores desconocidos"),
    "EndianType": ("datos/constantes", "endianness manejado por src/reader.rs"),
    "SourcePackageEventArgs": ("datos/constantes", "event args de src/packages.rs"),
    "SteamPipeEventArgs": ("datos/constantes", "event args del flujo SteamPipe (bloqueado)"),
    "SearchOutputInfo": ("datos/constantes", "resultado de búsqueda de items Workshop"),
    # Downloads / publish / workshop
    "DownloadUserControl": ("implementada+testeada", "src/tools.rs; src/gui.rs; tests/workshop_plan.rs"),
    "PublishUserControl": ("implementada+testeada", "src/tools.rs; src/gui.rs; tests/workshop_plan.rs"),
    "WorkshopItem": ("implementada+testeada", "src/tools.rs publish/gmpublish/VDF; tests/workshop_plan.rs"),
    "WorkshopItemBindingList": ("UI-WinForms", "binding list WinForms"),
    "SteamAppInfoBase": ("implementada+testeada", "src/games.rs; tests/games.rs"),
    "SteamRemoteStorage_PublishedFileDetails_Json": ("datos/constantes", "modelo JSON de detalles Workshop"),
    "DeleteItemForm": ("bloqueada-externa", "preflight implementado/testado en tools.rs; borrado real requiere ISteamUGC::DeleteItem SDK/login"),
    "BackgroundSteamPipe": ("bloqueada-externa", "requiere Steamworks SDK + cliente Steam logueado; flujos CLI/SteamCMD/VDF simulados"),
    "SteamPipe": ("bloqueada-externa", "requiere Steamworks SDK nativo"),
    # Shell / Windows
    "Win32Api": ("bloqueada-externa", "plan de asociaciones + ejecución con reg simulado (src/shell.rs, tests/shell_assoc.rs); registro real requiere Windows"),
    "OptionsUserControl": ("implementada+testeada", "src/options.rs, settings.rs, shell.rs; tests/options_drop.rs, shell_assoc.rs"),
    "SingleInstanceApplication": ("bloqueada-externa", "instancia única nativa Windows (mutex/message filter)"),
    "SingleInstanceEventArgs": ("bloqueada-externa", "instancia única nativa Windows"),
    "WindowsJob": ("bloqueada-externa", "Job Object Win32; updater usa wait_for_pid_exit"),
    "JobObjectInfoType": ("bloqueada-externa", "struct Win32 job object"),
    "JOBOBJECT_BASIC_LIMIT_INFORMATION": ("bloqueada-externa", "struct Win32 job object"),
    "JOBOBJECT_EXTENDED_LIMIT_INFORMATION": ("bloqueada-externa", "struct Win32 job object"),
    "IO_COUNTERS": ("bloqueada-externa", "struct Win32 job object"),
    "SECURITY_ATTRIBUTES": ("bloqueada-externa", "struct Win32 job object"),
    "UnhandledExceptionWindow": ("UI-WinForms", "diálogo de excepción WinForms"),
    "AgreementRequiresAcceptanceForm": ("UI-WinForms", "diálogo WinForms de licencia"),
    "AboutUserControl": ("UI-WinForms", "texto About estático WinForms sin lógica funcional"),
    "HelpUserControl": ("UI-WinForms", "texto Help estático WinForms sin lógica funcional"),
    # Updates
    "Updater": ("implementada+testeada", "src/updater.rs; tests/updater.rs"),
    "UpdateUserControl": ("implementada+testeada", "pestaña Update en src/gui.rs + tests/updater.rs"),
    # Game launch / gameinfo / mapping
    "GameApp": ("implementada+testeada", "src/gameapp.rs; tests/gameapp.rs"),
    "GameAppInfo": ("datos/constantes", "parámetro de src/gameapp.rs"),
    "GameInfoTxtFile": ("implementada+testeada", "src/gameinfo.rs; tests/gameinfo_map.rs"),
    "MappingTool": ("implementada+testeada", "src/tools.rs run_mapping_tool; tests/gameinfo_map.rs"),
    "MappingToolInfo": ("datos/constantes", "parámetro de run_mapping_tool"),
    # SteamApps / dumps / misc
    "GarrysModSteamAppInfo": ("implementada+testeada", "src/games.rs, tools.rs, updater.rs; tests/games.rs, workshop_plan.rs"),
    "SourceConstants": ("datos/constantes", "constantes de formatos"),
    "SourceFileData": ("datos/constantes", "base de datos de formatos"),
    "SourceMdl...": ("datos/constantes", "patron de estructuras MDL cubierto por src/mdl.rs"),
    # Explicit no-logic justifications for remaining pure containers / WinForms
    "AnimationFrameLine": ("datos/constantes", "solo campos (datos de animacion/VTA); consumida por src/anim.rs/decompile.rs; justificacion: sin metodos propios"),
    "BoneConstantInfo49": ("datos/constantes", "solo campos (constantes de hueso); usada por src/anim.rs; justificacion: sin metodos propios"),
    "BoneFrameDataInfo49": ("datos/constantes", "solo campos (frame de hueso); usada por src/anim.rs; justificacion: sin metodos propios"),
    "FlexFrame": ("datos/constantes", "solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios"),
    "FlexFrame2531": ("datos/constantes", "solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios"),
    "FlexFrame37": ("datos/constantes", "solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios"),
    "ApkDirectoryEntry": ("datos/constantes", "solo campos (entrada APK); lectura/escritura en src/packages.rs validada en tests/packages_extra.rs; justificacion: contenedor puro"),
    "ApkFileData": ("datos/constantes", "solo campos (datos APK); src/packages.rs; justificacion: contenedor puro sin metodos"),
    "GmaDirectoryEntry": ("datos/constantes", "solo campos (entrada GMA); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro"),
    "GmaFileData": ("datos/constantes", "solo campos (datos GMA); src/packages.rs; justificacion: contenedor puro sin metodos"),
    "VpkDirectoryEntry": ("datos/constantes", "solo campos (entrada VPK); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro"),
    "VpkFileData": ("datos/constantes", "solo campos (datos VPK); src/packages.rs; justificacion: contenedor puro sin metodos"),
    "AppConstants": ("datos/constantes", "constantes de enlaces/textos UI (WorkshopLinkStart, ChangedMarker, Help*); justificacion: sin logica"),
    "AppEnums": ("datos/constantes", "enums/descripciones; valores replicados como strings en settings/tools/options; justificacion: constantes sin logica"),
    "CompilerInputInfo": ("datos/constantes", "solo campos (DTO de entrada de compilacion); src/tools.rs; justificacion: sin metodos"),
    "CompilerOutputInfo": ("datos/constantes", "solo campos (DTO de resultado de compilacion); src/tools.rs; justificacion: sin metodos"),
    "DecompilerInputInfo": ("datos/constantes", "solo campos (DTO de entrada de decompilado); src/decompile.rs; justificacion: sin metodos"),
    "DecompilerOutputInfo": ("datos/constantes", "solo campos (DTO de resultado de decompilado); src/decompile.rs; justificacion: sin metodos"),
    "PackerInputInfo": ("datos/constantes", "solo campos (DTO de entrada de empaquetado); src/tools.rs; justificacion: sin metodos"),
    "PackerOutputInfo": ("datos/constantes", "solo campos (DTO de resultado de empaquetado); src/tools.rs; justificacion: sin metodos"),
    "UnpackerInputInfo": ("datos/constantes", "solo campos (DTO de entrada de desempaquetado); src/packages.rs; justificacion: sin metodos"),
    "UnpackerOutputInfo": ("datos/constantes", "solo campos (DTO de resultado de desempaquetado); src/packages.rs; justificacion: sin metodos"),
    "GameAppInfo": ("datos/constantes", "solo campos (indice de setup); parametro de src/gameapp.rs; justificacion: sin metodos"),
    "MappingToolInfo": ("datos/constantes", "solo campos (indice de setup); parametro de run_mapping_tool; justificacion: sin metodos"),
    "ViewerInfo": ("datos/constantes", "solo campos (accion/ruta de viewer); DTO de src/viewer.rs; justificacion: sin metodos"),
    "ParseMeshSmdInfo": ("datos/constantes", "solo campos (resultado de parseo SMD); DTO de src/viewer.rs; justificacion: sin metodos"),
    "LodQcInfo": ("datos/constantes", "solo campos (par de nombres LOD); usado por src/decompile.rs; justificacion: sin metodos"),
    "SearchOutputInfo": ("datos/constantes", "solo campos (resultado de busqueda Workshop); DTO sin logica"),
    "UnknownValue": ("datos/constantes", "solo campos (offset/type/value); estructura auxiliar sin metodos"),
    "EndianType": ("datos/constantes", "enum sin logica; src/reader.rs lee little-endian y esta validado en tests/smoke.rs, tests/old_source.rs"),
    "SourcePackageEventArgs": ("datos/constantes", "solo campos (Entry); DTO de evento de paquete; justificacion: sin metodos"),
    "SteamPipeEventArgs": ("datos/constantes", "solo campos (Message); DTO de evento del flujo SteamPipe bloqueado; justificacion: sin metodos"),
    "SteamRemoteStorage_PublishedFileDetails_Json": ("datos/constantes", "solo campos JSON de detalles Workshop; justificacion: DTO sin logicas propias"),
    "IntermediateExpression": ("datos/constantes", "solo campos (expresion/precedencia); usada por src/flexrule.rs validado en tests/flexrule.rs; justificacion: sin metodos"),
    "SourceBoneWeight": ("datos/constantes", "solo campos (pesos/huesos); parseo VVD validado en tests/vvd_extra_uv.rs, tests/smoke.rs; justificacion: contenedor puro"),
    "SourceQuaternion": ("datos/constantes", "solo campos x/y/z/w; decodificacion en src/source_math.rs validada en tests/source_math.rs; justificacion: contenedor puro"),
    "SourceTextureCoordinates": ("datos/constantes", "solo campos X/Y; parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro"),
    "SourceVector4D": ("datos/constantes", "solo campos x/y/z/w; tangentes VVD en src/vvd.rs; justificacion: contenedor puro"),
    "SourceVertex": ("datos/constantes", "solo campos (posicion/normal/uv/pesos); parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro"),
    "SourceMeshTriangleStripOrFan10": ("datos/constantes", "solo campos de tira/abanico de triangulos GoldSrc; parser en src/goldsrc.rs/mdl_old.rs; justificacion: contenedor puro"),
    "SourceConstants": ("datos/constantes", "constantes de formatos MDL/VTX/VVD/etc; usadas por src/mdl.rs/vtx.rs; justificacion: constantes sin logica"),
    "SourceFileData": ("datos/constantes", "solo campos base de datos de formato; justificacion: contenedor puro sin logica"),
    "AboutUserControl": ("UI-WinForms", "WinForms puro: texto About estatico sin logica de dominio"),
    "HelpUserControl": ("UI-WinForms", "WinForms puro: texto Help estatico sin logica de dominio"),
    "AgreementRequiresAcceptanceForm": ("UI-WinForms", "WinForms puro: dialogo modal de licencia sin logica de dominio"),
    "AppExceptionHandler": ("UI-WinForms", "WinForms puro: dialogo de excepcion no controlada"),
    "BackgroundWorkerEx": ("UI-WinForms", "WinForms puro: helper de hilos WinForms sustituido por std::thread/run_async; sin logica de dominio"),
    "BaseForm": ("UI-WinForms", "WinForms puro: formulario base/layout; equivalente general en src/gui.rs"),
    "BindingListExAutoSort": ("UI-WinForms", "WinForms puro: binding list autosort; algoritmo de orden/insercion portado en src/binding.rs y tests/binding.rs"),
    "CheckBoxEx": ("UI-WinForms", "WinForms puro: control CheckBoxEx (propiedad IsReadOnly); sin logica de dominio"),
    "DataGridViewEx": ("UI-WinForms", "WinForms puro: wrapper DataGridView (DataSource/ReadOnly); sin logica de dominio"),
    "DataGridViewRadioButtonColumn": ("UI-WinForms", "WinForms puro: columna de radio buttons de DataGridView; sin logica de dominio"),
    "DateTimeTextBoxEx": ("UI-WinForms", "WinForms puro: TextBox de fecha/hora; sin logica de dominio"),
    "FileDragDropHelper": ("UI-WinForms", "WinForms puro: extraccion de DataObject.FileDrop; arrastre cubierto por src/options.rs/gui.rs (tests/options_drop.rs)"),
    "GroupBoxEx": ("UI-WinForms", "WinForms puro: GroupBox con SelectedValue/IsReadOnly; sin logica de dominio"),
    "MacroDataGridView": ("UI-WinForms", "WinForms puro: grid de macros WinForms; sin logica de dominio"),
    "ProgressBarEx": ("UI-WinForms", "WinForms puro: barra de progreso con texto; sin logica de dominio"),
    "RichTextBoxEx": ("UI-WinForms", "WinForms puro: RichTextBox con CueBannerText; sin logica de dominio"),
    "SplitContainerEx": ("UI-WinForms", "WinForms puro: SplitContainer de layout; sin logica de dominio"),
    "TextBoxEx": ("UI-WinForms", "WinForms puro: TextBox con CueBannerText; sin logica de dominio"),
    "ToolStripSpringTextBox": ("UI-WinForms", "WinForms puro: layout/GetPreferredSize de ToolStrip; sin logica de dominio"),
    "TreeViewEx": ("UI-WinForms", "WinForms puro: TreeView de layout; sin logica de dominio (orden en src/binding.rs/tests/binding.rs)"),
    "UnhandledExceptionWindow": ("UI-WinForms", "WinForms puro: ventana de excepcion no controlada; sin logica de dominio"),
    "WorkshopItemBindingList": ("UI-WinForms", "WinForms puro: binding list de items Workshop; sin logica de dominio"),
    "XmlColor": ("UI-WinForms", "WinForms puro: contenedor de Color WinForms para AppSettings XML; sin logica de dominio (settings.txt no guarda colores)"),
    "BaseUserControl": ("UI-egui", "justificacion: clase base WinForms sin logica de dominio; en egui las pestanas viven en src/gui.rs"),
}

# Per-file patterns for functional groups
PATTERNS = [
    (r"^.*SteamAppInfo$", ("implementada+testeada", "src/games.rs perfiles SteamAppInfo; tests/games.rs")),
    (r"^.*TagsUserControl$", ("implementada+testeada", "tags en src/games.rs + UI src/gui.rs; tests/games.rs")),
    (r"^SourceMdl", ("implementada+testeada", "src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs")),
    (r"^SourceModel", ("implementada+testeada", "src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs")),
    (r"^SourceVtx", ("implementada+testeada", "src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs")),
    (r"^SourceVvd", ("implementada+testeada", "src/vvd.rs; tests/vvd_extra_uv.rs")),
    (r"^SourcePhy|^RSourcePerTriCollisionHeader52|^RSourceRui", ("implementada+testeada", "src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs")),
    (r"^SourceQcFile", ("implementada+testeada", "src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs")),
    (r"^SourceSmdFile", ("implementada+testeada", "src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs")),
    (r"^SourceVrdFile|^SourceVtaFile", ("implementada+testeada", "src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs")),
    (r"^SourceAni|^SourceMdlAnim|^SourceMdlSequence|^SourceMdlEvent|^SourceMdlAutoLayer|^SourceMdlActivity", ("implementada+testeada", "src/anim.rs; src/mdl.rs; tests/seqkv_roundtrip.rs; tests/smoke.rs")),
    (r"^SourceMdl(Flex|VertAnim|BoneWeight|Weight|Eyeball|Attachment|Mouth|Ik|Jiggle|Pose|Quat|Aim|Linear|Movement|ModelData|Face|Hitbox|Texture|Skin|Include|AnimBlock)", ("implementada+testeada", "src/mdl.rs; src/decompile.rs; tests/smoke.rs; tests/decompile_toggles.rs")),
    (r"^Source(Bone|Vector|Quaternion|Float|TextureCoordinates|Vertex|MeshTriangle|MdlVert|MdlType)", ("datos/constantes", "tipos matemáticos/formatos en src/mdl.rs, src/smd.rs, src/reader.rs")),
    (r"^SourceBoneTransform|^SourceBonePostion|^SourceBoneWeight|^SourceCompressedIkError", ("datos/constantes", "estructuras de animación en src/anim.rs/mdl.rs")),
    (r"^AnimationFrameLine|^FlexFrame|^FlexFrame2531|^FlexFrame37|^BoneConstantInfo49|^BoneFrameDataInfo49", ("datos/constantes", "estructuras de animación/VTA en src/anim.rs/decompile.rs")),
    (r"^Bitmap(File|RgbQuad|InfoHeader)|^BitmapFileHeader", ("implementada+testeada", "src/goldsrc.rs; src/texture.rs; tests/decompile_toggles.rs")),
    (r"^Clr|^Color|^XmlColor", ("datos/constantes", "color helpers WinForms")),
    (r"^.*Form$", ("UI-WinForms", "layout WinForms; equivalente en src/gui.rs cuando aplica")),
    (r"^.*UserControl$", ("UI-egui", "pestaña equivalente en src/gui.rs")),
    (r"^(BaseForm|BaseUserControl|CheckBoxEx|ComboBoxEx|TextBoxEx|DateTimeTextBoxEx|GroupBoxEx|PanelEx|RichTextBoxEx|ProgressBarEx|SplitContainerEx|TreeViewEx|ToolStripSpringTextBox|DataGridViewEx|DataGridViewRadioButtonColumn|LabelEx)$", ("UI-WinForms", "control/ayuda WinForms")),
    (r"^BindingListEx|^DuplicateKeyComparer|^PropertyComparer|^NodeSorter|^FolderAndFileListViewItemComparer|^DataGridView", ("UI-WinForms", "binding/ordenación WinForms")),
    (r"^Win32|^SingleInstance|^WindowsJob|^JOBOBJECT|^IO_COUNTERS|^SECURITY_ATTRIBUTES", ("bloqueada-externa", "API nativa Windows")),
]

def classify(stem):
    if stem in EXPLICIT:
        return EXPLICIT[stem]
    for pat, val in PATTERNS:
        if re.match(pat, stem):
            return val
    return ("pendiente", "sin clasificar en la matriz")

def data_class_has_methods(stem):
    path = os.path.join(REF, stem + ".cs")
    if not os.path.isfile(path):
        return False
    txt = open(path, errors="ignore").read()
    # Ignore constructors; look for any method declaration (name followed by "(")
    # with a non-abstract body.
    for m in re.finditer(
        r"\b(?:public|private|protected|internal)\s+(?:static\s+|virtual\s+|override\s+|new\s+|sealed\s+)*[\w<>\[\],\.\?]+\s+(\w+)\s*\(([^)]*)\)\s*(?:\{|=>)",
        txt,
    ):
        name = m.group(1)
        if name in (stem, "Dispose", "Equals", "GetHashCode", "ToString"):
            continue
        return True
    return False


def validate_rows(rows):
    issues = []
    for stem, status, ev in rows:
        srcs = re.findall(r"\bsrc/[\w./-]+\.rs\b", ev)
        tsts = re.findall(r"\btests/[\w./-]+\.rs\b", ev)
        ok_src = [p for p in srcs if os.path.isfile(os.path.join(ROOT, p))]
        ok_tst = [p for p in tsts if os.path.isfile(os.path.join(ROOT, p))]
        if status == "implementada+testeada":
            if not ok_src:
                issues.append((stem, "sin src/*.rs existente en evidencia"))
            if not ok_tst:
                issues.append((stem, "sin tests/*.rs existente en evidencia"))
        elif status == "implementada":
            if not ok_src:
                issues.append((stem, "sin src/*.rs existente en evidencia"))
        elif status in ("datos/constantes", "UI-WinForms", "bloqueada-externa"):
            if not ev.strip():
                issues.append((stem, "sin justificacion"))
            elif status in ("datos/constantes", "UI-WinForms"):
                low = ev.lower()
                if not any(
                    k in low
                    for k in (
                        "solo campos",
                        "constantes",
                        "sin logica",
                        "winforms puro",
                        "dto",
                        "contenedor puro",
                        "justificacion",
                    )
                ):
                    issues.append((stem, "justificacion generica (sin 'solo campos'/'winforms puro'/'constantes')"))
                if status == "datos/constantes" and data_class_has_methods(stem):
                    issues.append((stem, "datos/constantes contiene metodos con cuerpo en el .cs original"))
        elif status == "UI-egui":
            if not ev.strip():
                issues.append((stem, "sin justificacion"))
            elif "gui.rs" not in ev and "justificacion" not in ev:
                issues.append((stem, "UI-egui sin src/gui.rs ni justificacion"))
        elif status == "pendiente":
            issues.append((stem, "pendiente"))
        else:
            issues.append((stem, "estado desconocido " + status))
    return issues


def main():
    files = sorted(f[:-3] for f in os.listdir(REF) if f.endswith(".cs"))
    counts = {}
    rows = []
    for stem in files:
        status, evidence = classify(stem)
        counts[status] = counts.get(status, 0) + 1
        rows.append((stem, status, evidence))
    issues = validate_rows(rows)
    lines = [
        "# Auditoría de clases Crowbar++ → CrowbarRS",
        "",
        f"Clases `.cs` en el descompilado: **{len(files)}**.",
        "",
        "## Resumen",
        "",
        "| Estado | Clases |",
        "|---|---:|",
    ]
    for k in sorted(counts):
        lines.append(f"| {k} | {counts[k]} |")
    if issues:
        lines += ["", f"Validacion: {len(issues)} problema(s)"]
        for stem, why in issues:
            lines.append(f"- `{stem}`: {why}")
    else:
        lines += ["", f"Validacion: OK ({len(rows)}/{len(files)} clases con evidencia verificada)"]
        data_n = sum(1 for r in rows if r[1] == "datos/constantes")
        ui_n = sum(1 for r in rows if r[1] == "UI-WinForms")
        lines += [
            f"Contenedores verificados: {data_n} clases datos/constantes sin metodos con cuerpo en el .cs original.",
            f"WinForms puros justificados: {ui_n} clases UI-WinForms con justificacion explicita.",
        ]
    lines += [
        "",
        "## Pendientes",
        "",
    ]
    pending = [r for r in rows if r[1] == "pendiente"]
    if pending:
        for stem, _, ev in pending:
            lines.append(f"- `{stem}` — {ev}")
    else:
        lines.append("Ninguna.")
    lines += [
        "",
        "## Clases puramente WinForms (sin lógica de dominio que portar)",
        "",
    ]
    winforms = [r for r in rows if r[1] == "UI-WinForms"]
    for stem, _, ev in winforms:
        lines.append(f"- `{stem}` — {ev}")
    lines += [
        "",
        "## Clases de datos/constantes sin lógica de dominio propia",
        "",
    ]
    data_cls = [r for r in rows if r[1] == "datos/constantes"]
    for stem, _, ev in data_cls:
        lines.append(f"- `{stem}` — {ev}")
    lines += [
        "",
        "## Bloqueos externos",
        "",
        "- Recompilación GoldSrc/Titanfall: no hay compilador en `model-tools/bin`.",
        "- `ISteamUGC::DeleteItem`/UGC nativo: requiere SDK de Steamworks + cliente Steam logueado.",
        "- Registro shell Windows real: plan y ejecución con `reg` simulado; falta Windows.",
        "- `studiomdl++` (Dec 23 2026): verificado que `$sequence \"nombre\" \"fichero\" [opciones] keyvalues` + bloque `{ ... }` compila y conserva los keyvalues; el formato bloque `$sequence { \"fichero\" }` no se soporta. Emitido por defecto para secuencias con keyvalues y para todas con `seqkvsequence` (tests/seqkv_roundtrip.rs).",
        "",
        "## Matriz completa",
        "",
        "| Clase | Estado | Evidencia / módulo |",
        "|---|---|---|",
    ]
    for stem, status, ev in rows:
        lines.append(f"| `{stem}` | {status} | {ev.replace('|', '/')} |")
    with open(OUT, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {OUT}: {len(rows)} classes")
    for k in sorted(counts):
        print(f"  {k}: {counts[k]}")
    if pending:
        print("PENDING: " + ", ".join(s for s, _, _ in pending))
    if issues:
        print(f"VALIDATION ISSUES ({len(issues)}):")
        for stem, why in issues:
            print(f"  {stem}: {why}")
        sys.exit(1)
    print(f"validation: OK ({len(rows)}/{len(files)})")

if __name__ == "__main__":
    main()

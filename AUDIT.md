# Auditoría de clases Crowbar++ → CrowbarRS

Clases `.cs` en el descompilado: **505**.

## Resumen

| Estado | Clases |
|---|---:|
| UI-WinForms | 23 |
| UI-egui | 2 |
| bloqueada-externa | 12 |
| datos/constantes | 45 |
| implementada+testeada | 423 |

Validacion: OK (505/505 clases con evidencia verificada)
Contenedores verificados: 45 clases datos/constantes sin metodos con cuerpo en el .cs original.
WinForms puros justificados: 23 clases UI-WinForms con justificacion explicita.

## Pendientes

Ninguna.

## Clases puramente WinForms (sin lógica de dominio que portar)

- `AboutUserControl` — WinForms puro: texto About estatico sin logica de dominio
- `AgreementRequiresAcceptanceForm` — WinForms puro: dialogo modal de licencia sin logica de dominio
- `AppExceptionHandler` — WinForms puro: dialogo de excepcion no controlada
- `BackgroundWorkerEx` — WinForms puro: helper de hilos WinForms sustituido por std::thread/run_async; sin logica de dominio
- `BaseForm` — WinForms puro: formulario base/layout; equivalente general en src/gui.rs
- `BindingListExAutoSort` — WinForms puro: binding list autosort; algoritmo de orden/insercion portado en src/binding.rs y tests/binding.rs
- `CheckBoxEx` — WinForms puro: control CheckBoxEx (propiedad IsReadOnly); sin logica de dominio
- `DataGridViewEx` — WinForms puro: wrapper DataGridView (DataSource/ReadOnly); sin logica de dominio
- `DataGridViewRadioButtonColumn` — WinForms puro: columna de radio buttons de DataGridView; sin logica de dominio
- `DateTimeTextBoxEx` — WinForms puro: TextBox de fecha/hora; sin logica de dominio
- `FileDragDropHelper` — WinForms puro: extraccion de DataObject.FileDrop; arrastre cubierto por src/options.rs/gui.rs (tests/options_drop.rs)
- `GroupBoxEx` — WinForms puro: GroupBox con SelectedValue/IsReadOnly; sin logica de dominio
- `HelpUserControl` — WinForms puro: texto Help estatico sin logica de dominio
- `MacroDataGridView` — WinForms puro: grid de macros WinForms; sin logica de dominio
- `ProgressBarEx` — WinForms puro: barra de progreso con texto; sin logica de dominio
- `RichTextBoxEx` — WinForms puro: RichTextBox con CueBannerText; sin logica de dominio
- `SplitContainerEx` — WinForms puro: SplitContainer de layout; sin logica de dominio
- `TextBoxEx` — WinForms puro: TextBox con CueBannerText; sin logica de dominio
- `ToolStripSpringTextBox` — WinForms puro: layout/GetPreferredSize de ToolStrip; sin logica de dominio
- `TreeViewEx` — WinForms puro: TreeView de layout; sin logica de dominio (orden en src/binding.rs/tests/binding.rs)
- `UnhandledExceptionWindow` — WinForms puro: ventana de excepcion no controlada; sin logica de dominio
- `WorkshopItemBindingList` — WinForms puro: binding list de items Workshop; sin logica de dominio
- `XmlColor` — WinForms puro: contenedor de Color WinForms para AppSettings XML; sin logica de dominio (settings.txt no guarda colores)

## Clases de datos/constantes sin lógica de dominio propia

- `AnimationFrameLine` — solo campos (datos de animacion/VTA); consumida por src/anim.rs/decompile.rs; justificacion: sin metodos propios
- `ApkDirectoryEntry` — solo campos (entrada APK); lectura/escritura en src/packages.rs validada en tests/packages_extra.rs; justificacion: contenedor puro
- `ApkFileData` — solo campos (datos APK); src/packages.rs; justificacion: contenedor puro sin metodos
- `AppConstants` — constantes de enlaces/textos UI (WorkshopLinkStart, ChangedMarker, Help*); justificacion: sin logica
- `AppEnums` — enums/descripciones; valores replicados como strings en settings/tools/options; justificacion: constantes sin logica
- `BoneConstantInfo49` — solo campos (constantes de hueso); usada por src/anim.rs; justificacion: sin metodos propios
- `BoneFrameDataInfo49` — solo campos (frame de hueso); usada por src/anim.rs; justificacion: sin metodos propios
- `CompilerInputInfo` — solo campos (DTO de entrada de compilacion); src/tools.rs; justificacion: sin metodos
- `CompilerOutputInfo` — solo campos (DTO de resultado de compilacion); src/tools.rs; justificacion: sin metodos
- `DecompilerInputInfo` — solo campos (DTO de entrada de decompilado); src/decompile.rs; justificacion: sin metodos
- `DecompilerOutputInfo` — solo campos (DTO de resultado de decompilado); src/decompile.rs; justificacion: sin metodos
- `EndianType` — enum sin logica; src/reader.rs lee little-endian y esta validado en tests/smoke.rs, tests/old_source.rs
- `FlexFrame` — solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios
- `FlexFrame2531` — solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios
- `FlexFrame37` — solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios
- `GameAppInfo` — solo campos (indice de setup); parametro de src/gameapp.rs; justificacion: sin metodos
- `GmaDirectoryEntry` — solo campos (entrada GMA); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro
- `GmaFileData` — solo campos (datos GMA); src/packages.rs; justificacion: contenedor puro sin metodos
- `IntermediateExpression` — solo campos (expresion/precedencia); usada por src/flexrule.rs validado en tests/flexrule.rs; justificacion: sin metodos
- `LodQcInfo` — solo campos (par de nombres LOD); usado por src/decompile.rs; justificacion: sin metodos
- `MappingToolInfo` — solo campos (indice de setup); parametro de run_mapping_tool; justificacion: sin metodos
- `PackerInputInfo` — solo campos (DTO de entrada de empaquetado); src/tools.rs; justificacion: sin metodos
- `PackerOutputInfo` — solo campos (DTO de resultado de empaquetado); src/tools.rs; justificacion: sin metodos
- `ParseMeshSmdInfo` — solo campos (resultado de parseo SMD); DTO de src/viewer.rs; justificacion: sin metodos
- `SearchOutputInfo` — solo campos (resultado de busqueda Workshop); DTO sin logica
- `SourceBonePostionAndRotation06` — par position/rotation sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs
- `SourceBoneTransform06` — contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs
- `SourceBoneTransform10` — contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs
- `SourceBoneWeight` — solo campos (pesos/huesos); parseo VVD validado en tests/vvd_extra_uv.rs, tests/smoke.rs; justificacion: contenedor puro
- `SourceConstants` — constantes de formatos MDL/VTX/VVD/etc; usadas por src/mdl.rs/vtx.rs; justificacion: constantes sin logica
- `SourceFileData` — solo campos base de datos de formato; justificacion: contenedor puro sin logica
- `SourceMeshTriangleStripOrFan10` — solo campos de tira/abanico de triangulos GoldSrc; parser en src/goldsrc.rs/mdl_old.rs; justificacion: contenedor puro
- `SourcePackageEventArgs` — solo campos (Entry); DTO de evento de paquete; justificacion: sin metodos
- `SourceQuaternion` — solo campos x/y/z/w; decodificacion en src/source_math.rs validada en tests/source_math.rs; justificacion: contenedor puro
- `SourceTextureCoordinates` — solo campos X/Y; parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro
- `SourceVector4D` — solo campos x/y/z/w; tangentes VVD en src/vvd.rs; justificacion: contenedor puro
- `SourceVertex` — solo campos (posicion/normal/uv/pesos); parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro
- `SteamPipeEventArgs` — solo campos (Message); DTO de evento del flujo SteamPipe bloqueado; justificacion: sin metodos
- `SteamRemoteStorage_PublishedFileDetails_Json` — solo campos JSON de detalles Workshop; justificacion: DTO sin logicas propias
- `UnknownValue` — solo campos (offset/type/value); estructura auxiliar sin metodos
- `UnpackerInputInfo` — solo campos (DTO de entrada de desempaquetado); src/packages.rs; justificacion: sin metodos
- `UnpackerOutputInfo` — solo campos (DTO de resultado de desempaquetado); src/packages.rs; justificacion: sin metodos
- `ViewerInfo` — solo campos (accion/ruta de viewer); DTO de src/viewer.rs; justificacion: sin metodos
- `VpkDirectoryEntry` — solo campos (entrada VPK); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro
- `VpkFileData` — solo campos (datos VPK); src/packages.rs; justificacion: contenedor puro sin metodos

## Bloqueos externos

- Recompilación GoldSrc/Titanfall: no hay compilador en `model-tools/bin`.
- `ISteamUGC::DeleteItem`/UGC nativo: requiere SDK de Steamworks + cliente Steam logueado.
- Registro shell Windows real: plan y ejecución con `reg` simulado; falta Windows.
- `studiomdl++` (Dec 23 2026): verificado que `$sequence "nombre" "fichero" [opciones] keyvalues` + bloque `{ ... }` compila y conserva los keyvalues; el formato bloque `$sequence { "fichero" }` no se soporta. Emitido por defecto para secuencias con keyvalues y para todas con `seqkvsequence` (tests/seqkv_roundtrip.rs).

## Matriz completa

| Clase | Estado | Evidencia / módulo |
|---|---|---|
| `AboutUserControl` | UI-WinForms | WinForms puro: texto About estatico sin logica de dominio |
| `AccessedBytesDebugFile` | implementada+testeada | src/decompile.rs; tests/debug_info_and_view.rs |
| `AgreementRequiresAcceptanceForm` | UI-WinForms | WinForms puro: dialogo modal de licencia sin logica de dominio |
| `AnarchyArcadeSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `AnarchyArcadeTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `AnimationFrameLine` | datos/constantes | solo campos (datos de animacion/VTA); consumida por src/anim.rs/decompile.rs; justificacion: sin metodos propios |
| `ApkDirectoryEntry` | datos/constantes | solo campos (entrada APK); lectura/escritura en src/packages.rs validada en tests/packages_extra.rs; justificacion: contenedor puro |
| `ApkFile` | implementada+testeada | src/packages.rs apk_*; tests/packages_extra.rs |
| `ApkFileData` | datos/constantes | solo campos (datos APK); src/packages.rs; justificacion: contenedor puro sin metodos |
| `App` | implementada+testeada | src/settings.rs; src/tools.rs; src/gameapp.rs; tests/options_drop.rs; tests/gameapp.rs; tests/workshop_plan.rs |
| `AppConstants` | datos/constantes | constantes de enlaces/textos UI (WorkshopLinkStart, ChangedMarker, Help*); justificacion: sin logica |
| `AppEnums` | datos/constantes | enums/descripciones; valores replicados como strings en settings/tools/options; justificacion: constantes sin logica |
| `AppExceptionHandler` | UI-WinForms | WinForms puro: dialogo de excepcion no controlada |
| `AppSettings` | implementada+testeada | src/settings.rs; tests/options_drop.rs; tests/path_options.rs; tests/decompile_toggles.rs |
| `BackgroundSteamPipe` | bloqueada-externa | requiere Steamworks SDK + cliente Steam logueado; flujos CLI/SteamCMD/VDF simulados |
| `BackgroundWorkerEx` | UI-WinForms | WinForms puro: helper de hilos WinForms sustituido por std::thread/run_async; sin logica de dominio |
| `BaseForm` | UI-WinForms | WinForms puro: formulario base/layout; equivalente general en src/gui.rs |
| `BaseUserControl` | UI-egui | justificacion: clase base WinForms sin logica de dominio; en egui las pestanas viven en src/gui.rs |
| `Base_TagsUserControl` | implementada+testeada | src/tags.rs; tests/tags_control.rs |
| `BindingListEx` | implementada+testeada | src/binding.rs; tests/binding.rs |
| `BindingListExAutoSort` | UI-WinForms | WinForms puro: binding list autosort; algoritmo de orden/insercion portado en src/binding.rs y tests/binding.rs |
| `BitmapFile` | implementada+testeada | src/goldsrc.rs; src/texture.rs; tests/decompile_toggles.rs |
| `BitmapFileHeader` | implementada+testeada | src/goldsrc.rs; src/texture.rs; tests/decompile_toggles.rs |
| `BitmapInfoHeader` | implementada+testeada | src/goldsrc.rs; src/texture.rs; tests/decompile_toggles.rs |
| `BitmapRgbQuad` | implementada+testeada | src/goldsrc.rs; src/texture.rs; tests/decompile_toggles.rs |
| `BlackMesaSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `BlackMesaTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `BoneConstantInfo49` | datos/constantes | solo campos (constantes de hueso); usada por src/anim.rs; justificacion: sin metodos propios |
| `BoneFrameDataInfo49` | datos/constantes | solo campos (frame de hueso); usada por src/anim.rs; justificacion: sin metodos propios |
| `BufferedBinaryReader` | implementada+testeada | src/reader.rs; tests/smoke.rs, old_source.rs |
| `CheckBoxEx` | UI-WinForms | WinForms puro: control CheckBoxEx (propiedad IsReadOnly); sin logica de dominio |
| `CodenameCureSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `CodenameCureTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `Common` | implementada+testeada | src/flexrule.rs; src/decompile.rs; tests/flexrule.rs; tests/decompile_toggles.rs |
| `CompileUserControl` | implementada+testeada | src/gui.rs; src/tools.rs; tests/compile_pack_opts.rs |
| `Compiler` | implementada+testeada | src/tools.rs; tests/compile_pack_opts.rs |
| `CompilerInputInfo` | datos/constantes | solo campos (DTO de entrada de compilacion); src/tools.rs; justificacion: sin metodos |
| `CompilerOutputInfo` | datos/constantes | solo campos (DTO de resultado de compilacion); src/tools.rs; justificacion: sin metodos |
| `ContagionSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `ContagionTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `DataGridViewEx` | UI-WinForms | WinForms puro: wrapper DataGridView (DataSource/ReadOnly); sin logica de dominio |
| `DataGridViewRadioButtonColumn` | UI-WinForms | WinForms puro: columna de radio buttons de DataGridView; sin logica de dominio |
| `DateTimeTextBoxEx` | UI-WinForms | WinForms puro: TextBox de fecha/hora; sin logica de dominio |
| `DebugFormatModule` | implementada+testeada | src/decompile.rs; tests/debug_info_and_view.rs |
| `DecompileUserControl` | implementada+testeada | src/gui.rs; src/decompile.rs; tests/decompile_toggles.rs; tests/options_drop.rs |
| `Decompiler` | implementada+testeada | src/decompile.rs; tests/decompile_toggles.rs; tests/old_source.rs; tests/filename_integration.rs |
| `DecompilerInputInfo` | datos/constantes | solo campos (DTO de entrada de decompilado); src/decompile.rs; justificacion: sin metodos |
| `DecompilerOutputInfo` | datos/constantes | solo campos (DTO de resultado de decompilado); src/decompile.rs; justificacion: sin metodos |
| `DeleteItemForm` | bloqueada-externa | preflight implementado/testado en tools.rs; borrado real requiere ISteamUGC::DeleteItem SDK/login |
| `DownloadUserControl` | implementada+testeada | src/tools.rs; src/gui.rs; tests/workshop_plan.rs |
| `DuplicateKeyComparer` | implementada+testeada | src/binding.rs; tests/binding.rs |
| `EditUserControl` | UI-egui | pestana Edit de src/gui.rs; justificacion: navegacion/ruta QC sin logica propia (tests/compile_pack_opts.rs cubre compilacion) |
| `EndianType` | datos/constantes | enum sin logica; src/reader.rs lee little-endian y esta validado en tests/smoke.rs, tests/old_source.rs |
| `EntropyZero2SteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `EntropyZero2TagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `EnumHelper` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `EstrangedActITagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `FileDragDropHelper` | UI-WinForms | WinForms puro: extraccion de DataObject.FileDrop; arrastre cubierto por src/options.rs/gui.rs (tests/options_drop.rs) |
| `FileManager` | implementada+testeada | src/filemanager.rs, src/filenames.rs; tests/filemanager.rs, filenames.rs |
| `FileSeekLog` | implementada+testeada | src/mdl.rs debug_sections; tests/debug_info_and_view.rs |
| `FirefightReloadedSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `FirefightReloadedTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `FlexFrame` | datos/constantes | solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios |
| `FlexFrame2531` | datos/constantes | solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios |
| `FlexFrame37` | datos/constantes | solo campos (frame flex); usada por src/decompile.rs; justificacion: sin metodos propios |
| `FolderAndFileListViewItemComparer` | implementada+testeada | src/binding.rs; tests/binding.rs |
| `GameApp` | implementada+testeada | src/gameapp.rs; tests/gameapp.rs |
| `GameAppInfo` | datos/constantes | solo campos (indice de setup); parametro de src/gameapp.rs; justificacion: sin metodos |
| `GameInfoTxtFile` | implementada+testeada | src/gameinfo.rs; tests/gameinfo_map.rs |
| `GameSetup` | implementada+testeada | src/settings.rs; tests/path_options.rs, games.rs |
| `GarrysModSteamAppInfo` | implementada+testeada | src/games.rs, tools.rs, updater.rs; tests/games.rs, workshop_plan.rs |
| `GarrysModTagsUserControl` | implementada+testeada | src/tags.rs; src/games.rs; tests/tags_control.rs; tests/games.rs |
| `GarrysMod_AddonJson` | implementada+testeada | src/tools.rs create_addon_json/read_addon_json; tests/packages_extra.rs |
| `GenericsModule` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `GmaDirectoryEntry` | datos/constantes | solo campos (entrada GMA); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro |
| `GmaFile` | implementada+testeada | src/packages.rs gma_*; tests/packages_extra.rs |
| `GmaFileData` | datos/constantes | solo campos (datos GMA); src/packages.rs; justificacion: contenedor puro sin metodos |
| `GroupBoxEx` | UI-WinForms | WinForms puro: GroupBox con SelectedValue/IsReadOnly; sin logica de dominio |
| `HelpUserControl` | UI-WinForms | WinForms puro: texto Help estatico sin logica de dominio |
| `HfsDirectoryEntry` | implementada+testeada | src/hfs.rs HfsEntry; tests/hfs.rs |
| `HfsFile` | implementada+testeada | src/hfs.rs + src/packages.rs hfs_unpack_opts; tests/hfs.rs |
| `HfsFileData` | implementada+testeada | src/hfs.rs (HFS_ID/signature); tests/hfs.rs |
| `HfsMainDirectoryEntry` | implementada+testeada | src/hfs.rs parse_hfs; tests/hfs.rs |
| `HuntDownTheFreemanSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `HuntDownTheFreemanTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `IO_COUNTERS` | bloqueada-externa | struct Win32 job object |
| `IntermediateExpression` | datos/constantes | solo campos (expresion/precedencia); usada por src/flexrule.rs validado en tests/flexrule.rs; justificacion: sin metodos |
| `JBModSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `JBModTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `JOBOBJECT_BASIC_LIMIT_INFORMATION` | bloqueada-externa | struct Win32 job object |
| `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` | bloqueada-externa | struct Win32 job object |
| `JobObjectInfoType` | bloqueada-externa | struct Win32 job object |
| `Left4Dead2SteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `Left4Dead2TagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `LodQcInfo` | datos/constantes | solo campos (par de nombres LOD); usado por src/decompile.rs; justificacion: sin metodos |
| `LzhamApi` | implementada+testeada | vendor/lzham + src/lzham.rs; tests/packages_extra.rs |
| `MacroDataGridView` | UI-WinForms | WinForms puro: grid de macros WinForms; sin logica de dominio |
| `Main` | implementada+testeada | src/main.rs; tests/cli_options_parity.rs, options_drop.rs, gameapp.rs, gameinfo_map.rs |
| `MainForm` | implementada+testeada | src/options.rs; src/gui.rs; tests/options_drop.rs |
| `MappingTool` | implementada+testeada | src/tools.rs run_mapping_tool; tests/gameinfo_map.rs |
| `MappingToolInfo` | datos/constantes | solo campos (indice de setup); parametro de run_mapping_tool; justificacion: sin metodos |
| `MathModule` | implementada+testeada | src/updater.rs; src/decompile.rs; src/smd.rs; tests/updater.rs; tests/decompile_toggles.rs |
| `MilitaryConflictVietnamSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `MilitaryConflictVietnamTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `NodeSorter` | implementada+testeada | src/binding.rs; tests/binding.rs |
| `OptionsUserControl` | implementada+testeada | src/options.rs, settings.rs, shell.rs; tests/options_drop.rs, shell_assoc.rs |
| `PackUserControl` | implementada+testeada | src/gui.rs; src/tools.rs; tests/compile_pack_opts.rs; tests/packages_extra.rs |
| `Packer` | implementada+testeada | src/packages.rs; src/tools.rs; tests/packages_extra.rs; tests/compile_pack_opts.rs |
| `PackerInputInfo` | datos/constantes | solo campos (DTO de entrada de empaquetado); src/tools.rs; justificacion: sin metodos |
| `PackerOutputInfo` | datos/constantes | solo campos (DTO de resultado de empaquetado); src/tools.rs; justificacion: sin metodos |
| `ParseMeshSmdInfo` | datos/constantes | solo campos (resultado de parseo SMD); DTO de src/viewer.rs; justificacion: sin metodos |
| `ParseSMD` | implementada+testeada | src/viewer.rs SMD parser; tests/viewer_smoke.rs |
| `PatchUserControl` | implementada+testeada | src/gui.rs; src/patch.rs; tests/patch_smoke.rs |
| `ProgressBarEx` | UI-WinForms | WinForms puro: barra de progreso con texto; sin logica de dominio |
| `PropertyComparer` | implementada+testeada | src/binding.rs; tests/binding.rs |
| `PublishUserControl` | implementada+testeada | src/tools.rs; src/gui.rs; tests/workshop_plan.rs |
| `RSourcePerTriCollisionHeader52` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `RSourceRuiHeader53` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `RSourceRuiMeshHeader53` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `RichTextBoxEx` | UI-WinForms | WinForms puro: RichTextBox con CueBannerText; sin logica de dominio |
| `SECURITY_ATTRIBUTES` | bloqueada-externa | struct Win32 job object |
| `SearchOutputInfo` | datos/constantes | solo campos (resultado de busqueda Workshop); DTO sin logica |
| `SetUpGamesUserControl` | implementada+testeada | src/gui.rs; src/settings.rs; src/tools.rs; src/gameapp.rs; tests/autodetect.rs; tests/gameinfo_map.rs; tests/gameapp.rs |
| `SingleInstanceApplication` | bloqueada-externa | instancia única nativa Windows (mutex/message filter) |
| `SingleInstanceEventArgs` | bloqueada-externa | instancia única nativa Windows |
| `SourceAniFile49` | implementada+testeada | src/anim.rs; src/mdl.rs; tests/seqkv_roundtrip.rs; tests/smoke.rs |
| `SourceAniFile52` | implementada+testeada | src/anim.rs; src/mdl.rs; tests/seqkv_roundtrip.rs; tests/smoke.rs |
| `SourceAniFrameAnim49` | implementada+testeada | src/anim.rs; src/mdl.rs; tests/seqkv_roundtrip.rs; tests/smoke.rs |
| `SourceAniFrameAnim52` | implementada+testeada | src/anim.rs; src/mdl.rs; tests/seqkv_roundtrip.rs; tests/smoke.rs |
| `SourceBonePostionAndRotation06` | datos/constantes | par position/rotation sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs |
| `SourceBoneTransform06` | datos/constantes | contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs |
| `SourceBoneTransform10` | datos/constantes | contenedor de 4 SourceVector sin metodos (solo campos); parser legacy en src/mdl_old.rs validado en tests/old_source.rs |
| `SourceBoneWeight` | datos/constantes | solo campos (pesos/huesos); parseo VVD validado en tests/vvd_extra_uv.rs, tests/smoke.rs; justificacion: contenedor puro |
| `SourceConstants` | datos/constantes | constantes de formatos MDL/VTX/VVD/etc; usadas por src/mdl.rs/vtx.rs; justificacion: constantes sin logica |
| `SourceFileData` | datos/constantes | solo campos base de datos de formato; justificacion: contenedor puro sin logica |
| `SourceFileNamesModule` | implementada+testeada | src/filenames.rs; tests/filenames.rs, filename_integration.rs |
| `SourceFilmmakerTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `SourceFloat16bits` | implementada+testeada | src/source_math.rs; src/anim.rs; tests/source_math.rs |
| `SourceFloat8bits` | implementada+testeada | src/source_math.rs; tests/source_math.rs |
| `SourceMdlActivityModifier` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAimAtBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimBlock` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimGroup31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimGroup37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimTag` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimation37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc36` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc49` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc52` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDesc53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationDescBase` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationSection` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationValue` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationValue10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationValue2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAnimationValuePointer` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAttachment` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAttachment10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAttachment2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAttachment37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAutoLayer` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAutoLayer37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAxisInterpBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlAxisInterpBone2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodyPart37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBodygroupPreset` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone52` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBone53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneController37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneDesc37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBonePosition06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneRotation06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneTransform` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneWeight31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlBoneWeight37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlCompressedIkError` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEvent` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEvent06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEvent10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEvent37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEyeball` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEyeball2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlEyeball37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFace04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFaceVertexInfo04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile36` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile49` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile52` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFile53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData36` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData49` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData52` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileData53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFileDataBase` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlex` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlex2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlex37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlexController` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlexControllerUi` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlexDesc` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlexOp` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlFlexRule` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitbox37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitboxSet` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitboxSet2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitboxSet31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitboxSet32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlHitboxSet37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkChain` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkChain37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkChain53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkError37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkLink` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkLink37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkLink53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkLock` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkLock37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkRule` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkRule37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIkRule53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlIncludeModel2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlJiggleBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlLinearBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlLocalHierarchy` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMesh37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMeshVertexData` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModel37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModelData06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModelGroup` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlModelVertexData` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMouth` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlMovement` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlNormal04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlPivot06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlPivot10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlPoseParamDesc` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlPoseParamDesc2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlQuatInterpBone` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlQuatInterpBone2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlQuatInterpBoneInfo` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlQuatInterpInfo2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequence04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc36` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDesc37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceDescBase` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceGroup10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceGroup2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceGroup31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceGroup37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceGroupFileHeader10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSequenceValue04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlSkinFamily` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTangent2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTexture37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlTriangleVertex06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlType0Vertex2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlType1Vertex2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlType2Vertex2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertAnim` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertAnim2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertAnim37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertAnimWrinkle` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertex04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertex31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertex37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlVertexInfo10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlWeightList` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlWeighting14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlWeightingBoneData14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMdlWeightingHeader14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; tests/smoke.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceMeshTriangleStripOrFan10` | datos/constantes | solo campos de tira/abanico de triangulos GoldSrc; parser en src/goldsrc.rs/mdl_old.rs; justificacion: contenedor puro |
| `SourceModel` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel04` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel06` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel10` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel14` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel2531` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel31` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel32` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel36` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel37` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel49` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel52` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModel53` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModelProgressEventArgs` | implementada+testeada | src/mdl.rs; src/mdl_old.rs; src/decompile.rs; tests/old_source.rs; tests/decompile_toggles.rs |
| `SourceModule06` | implementada+testeada | src/studio_controls.rs; tests/helpers.rs |
| `SourceModule10` | implementada+testeada | src/studio_controls.rs; tests/helpers.rs |
| `SourceModule2531` | implementada+testeada | src/studio_controls.rs; tests/helpers.rs |
| `SourcePackage` | implementada+testeada | src/packages.rs dispatch; tests/packages_extra.rs |
| `SourcePackageApk` | implementada+testeada | src/packages.rs; tests/packages_extra.rs |
| `SourcePackageDirectoryEntry` | implementada+testeada | src/package_entry.rs; src/packages.rs; tests/package_entry.rs; tests/packages_extra.rs |
| `SourcePackageEventArgs` | datos/constantes | solo campos (Entry); DTO de evento de paquete; justificacion: sin metodos |
| `SourcePackageFile` | implementada+testeada | src/packages.rs; tests/packages_extra.rs; tests/hfs.rs |
| `SourcePackageFileData` | implementada+testeada | src/packages.rs; tests/packages_extra.rs; tests/hfs.rs |
| `SourcePackageGma` | implementada+testeada | src/packages.rs; tests/packages_extra.rs |
| `SourcePackageVpk` | implementada+testeada | src/packages.rs; tests/packages_extra.rs |
| `SourcePhyAnimatedFrictionSection` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyCollisionData` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyCollisionPair` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyConvexMesh` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyEditParamsSection` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyFace` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyFile` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyFileData` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyPhysCollisionModel` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyRagdollConstraint` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourcePhyVertex` | implementada+testeada | src/phy.rs; src/mdl.rs; tests/smoke.rs; tests/patch_smoke.rs |
| `SourceQcFile` | implementada+testeada | src/decompile.rs QC generation; tests/decompile_qc_toggles.rs, old_source.rs |
| `SourceQcFile06` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile10` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile14` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile2531` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile31` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile32` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile36` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile37` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile49` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile52` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQcFile53` | implementada+testeada | src/decompile.rs; tests/decompile_qc_toggles.rs; tests/old_source.rs |
| `SourceQuaternion` | datos/constantes | solo campos x/y/z/w; decodificacion en src/source_math.rs validada en tests/source_math.rs; justificacion: contenedor puro |
| `SourceQuaternion48bits` | implementada+testeada | src/source_math.rs; src/anim.rs; tests/source_math.rs |
| `SourceQuaternion48bitsAssumedW` | implementada+testeada | src/source_math.rs; tests/source_math.rs |
| `SourceQuaternion48bitsSmallest3` | implementada+testeada | src/source_math.rs; tests/source_math.rs |
| `SourceQuaternion48bitsViaBytes` | implementada+testeada | src/source_math.rs; tests/source_math.rs |
| `SourceQuaternion64bits` | implementada+testeada | src/source_math.rs; src/anim.rs; tests/source_math.rs |
| `SourceSmdFile04` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile06` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile10` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile14` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile2531` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile31` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile32` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile36` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile37` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile49` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile52` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceSmdFile53` | implementada+testeada | src/smd.rs; tests/viewer_smoke.rs; tests/decompile_toggles.rs |
| `SourceTextureCoordinates` | datos/constantes | solo campos X/Y; parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro |
| `SourceVector` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `SourceVector48bits` | implementada+testeada | src/source_math.rs; tests/source_math.rs |
| `SourceVector4D` | datos/constantes | solo campos x/y/z/w; tangentes VVD en src/vvd.rs; justificacion: contenedor puro |
| `SourceVertex` | datos/constantes | solo campos (posicion/normal/uv/pesos); parser VVD en src/vvd.rs validado en tests/vvd_extra_uv.rs; justificacion: contenedor puro |
| `SourceVrdFile37` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVrdFile49` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVrdFile52` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVrdFile53` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtaFile2531` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtaFile37` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtaFile49` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtaFile52` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtaFile53` | implementada+testeada | src/decompile.rs; tests/decompile_extra_toggles.rs; tests/decompile_toggles.rs |
| `SourceVtxBodyPart06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxBodyPart07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxBodyPart107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxBoneStateChange06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxBoneStateChange07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxBoneStateChange107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFile06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFile07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFile107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFileData06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFileData07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxFileData107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMaterialReplacement06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMaterialReplacement07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMaterialReplacementList06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMaterialReplacementList07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMesh06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMesh07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxMesh107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModel06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModel07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModel107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModelLod06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModelLod07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxModelLod107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStrip06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStrip07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStrip107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStripGroup06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStripGroup07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxStripGroup107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxVertex06` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxVertex07` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVtxVertex107` | implementada+testeada | src/vtx.rs; tests/decompile_toggles.rs; tests/packages_extra.rs |
| `SourceVvdExtraData04` | implementada+testeada | src/vvd.rs; tests/vvd_extra_uv.rs |
| `SourceVvdFile04` | implementada+testeada | src/vvd.rs; tests/vvd_extra_uv.rs |
| `SourceVvdFileData04` | implementada+testeada | src/vvd.rs; tests/vvd_extra_uv.rs |
| `SourceVvdFixup04` | implementada+testeada | src/vvd.rs; tests/vvd_extra_uv.rs |
| `SplitContainerEx` | UI-WinForms | WinForms puro: SplitContainer de layout; sin logica de dominio |
| `SteamAppInfoBase` | implementada+testeada | src/games.rs; tests/games.rs |
| `SteamAppUserInfo` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `SteamLibraryPath` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `SteamPipe` | bloqueada-externa | requiere Steamworks SDK nativo |
| `SteamPipeEventArgs` | datos/constantes | solo campos (Message); DTO de evento del flujo SteamPipe bloqueado; justificacion: sin metodos |
| `SteamRemoteStorage_PublishedFileDetails_Json` | datos/constantes | solo campos JSON de detalles Workshop; justificacion: DTO sin logicas propias |
| `StringClass` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `TextBoxEx` | UI-WinForms | WinForms puro: TextBox con CueBannerText; sin logica de dominio |
| `ToolStripSpringTextBox` | UI-WinForms | WinForms puro: layout/GetPreferredSize de ToolStrip; sin logica de dominio |
| `TreeViewEx` | UI-WinForms | WinForms puro: TreeView de layout; sin logica de dominio (orden en src/binding.rs/tests/binding.rs) |
| `UnhandledExceptionWindow` | UI-WinForms | WinForms puro: ventana de excepcion no controlada; sin logica de dominio |
| `UnknownValue` | datos/constantes | solo campos (offset/type/value); estructura auxiliar sin metodos |
| `UnpackUserControl` | implementada+testeada | src/gui.rs; src/packages.rs; tests/packages_extra.rs; tests/options_drop.rs |
| `Unpacker` | implementada+testeada | src/packages.rs; tests/packages_extra.rs |
| `UnpackerInputInfo` | datos/constantes | solo campos (DTO de entrada de desempaquetado); src/packages.rs; justificacion: sin metodos |
| `UnpackerOutputInfo` | datos/constantes | solo campos (DTO de resultado de desempaquetado); src/packages.rs; justificacion: sin metodos |
| `UpdateUserControl` | implementada+testeada | pestaña Update en src/gui.rs + tests/updater.rs |
| `Updater` | implementada+testeada | src/updater.rs; tests/updater.rs |
| `VersionModule` | implementada+testeada | src/updater.rs; tests/updater.rs |
| `ViewUserControl` | implementada+testeada | src/gui.rs; src/viewer.rs; src/decompile.rs; tests/viewer_smoke.rs; tests/debug_info_and_view.rs |
| `Viewer` | implementada+testeada | src/viewer.rs; tests/viewer_smoke.rs; tests/viewer_skin.rs |
| `ViewerInfo` | datos/constantes | solo campos (accion/ruta de viewer); DTO de src/viewer.rs; justificacion: sin metodos |
| `VpkDirectoryEntry` | datos/constantes | solo campos (entrada VPK); src/packages.rs validado en tests/packages_extra.rs; justificacion: contenedor puro |
| `VpkFile` | implementada+testeada | src/packages.rs vpk_*; tests/packages_extra.rs |
| `VpkFileData` | datos/constantes | solo campos (datos VPK); src/packages.rs; justificacion: contenedor puro sin metodos |
| `VpkTitanfallEntryBlock` | implementada+testeada | src/packages.rs VPK Titanfall v196610; tests/packages_extra.rs |
| `WilsonChroniclesSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `WilsonChroniclesTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |
| `Win32Api` | bloqueada-externa | plan de asociaciones + ejecución con reg simulado (src/shell.rs, tests/shell_assoc.rs); registro real requiere Windows |
| `WindowsJob` | bloqueada-externa | Job Object Win32; updater usa wait_for_pid_exit |
| `Workarounds` | implementada+testeada | src/helpers.rs; tests/helpers.rs |
| `WorkshopItem` | implementada+testeada | src/tools.rs publish/gmpublish/VDF; tests/workshop_plan.rs |
| `WorkshopItemBindingList` | UI-WinForms | WinForms puro: binding list de items Workshop; sin logica de dominio |
| `XmlColor` | UI-WinForms | WinForms puro: contenedor de Color WinForms para AppSettings XML; sin logica de dominio (settings.txt no guarda colores) |
| `ZombiePanicSourceSteamAppInfo` | implementada+testeada | src/games.rs perfiles SteamAppInfo; tests/games.rs |
| `ZombiePanicSourceTagsUserControl` | implementada+testeada | tags en src/games.rs + UI src/gui.rs; tests/games.rs |

// =============================================================================
// EH3D-STENCILCAM - src/reasons.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The reasons of this program's own refusals in the language of the window. The settings file, the tables of the crib, the profile and the layout write their
//! reasons in English, which is what the command line prints; the window matches each one against the sentences below and puts the same values into the sentence
//! of the person's language. A reason that is not in the table (of a library or of the system) is shown as it came.

use crate::lang::{fill, Lang};

/// The sentence of a line of the settings file: its second place is a reason itself.
const AT_LINE: usize = 0;

/// Each sentence in the order of [`Lang::ALL`]. The English one is exactly what the program writes; a longer ending comes before a shorter one that also fits.
const SENTENCES: &[[&str; 8]] = &[
    ["line {0}: {1}", "línea {0}: {1}", "Zeile {0}: {1}", "ligne {0} : {1}", "riga {0}: {1}", "{0} 行目: {1}", "第 {0} 行：{1}", "linha {0}: {1}"],
    ["'{0}' is not 'key = value'", "«{0}» no es «clave = valor»", "„{0}“ ist nicht „Schlüssel = Wert“", "« {0} » n'est pas « clé = valeur »", "«{0}» non è «chiave = valore»", "「{0}」は「キー = 値」の形ではありません", "“{0}”不是“键 = 值”", "«{0}» não é «chave = valor»"],
    ["'{0}' is not a setting", "«{0}» no es un ajuste", "„{0}“ ist keine Einstellung", "« {0} » n'est pas un réglage", "«{0}» non è un'impostazione", "「{0}」という設定はありません", "“{0}”不是设置项", "«{0}» não é uma definição"],
    ["{0} is given twice", "{0} está dos veces", "{0} ist zweimal angegeben", "{0} est donné deux fois", "{0} è indicato due volte", "{0} が 2 回指定されています", "{0} 出现了两次", "{0} aparece duas vezes"],
    ["{0} has no value", "{0} no tiene valor", "{0} hat keinen Wert", "{0} n'a pas de valeur", "{0} non ha un valore", "{0} に値がありません", "{0} 没有值", "{0} não tem valor"],
    ["{0} '{1}' must be 0 (no estimate) or a number from {2} to {3} mm/min", "{0} «{1}» debe ser 0 (sin estimación) o un número de {2} a {3} mm/min", "{0} „{1}“ muss 0 (keine Schätzung) oder eine Zahl von {2} bis {3} mm/min sein", "{0} « {1} » doit être 0 (sans estimation) ou un nombre de {2} à {3} mm/min", "{0} «{1}» deve essere 0 (nessuna stima) o un numero da {2} a {3} mm/min", "{0}「{1}」は 0（見積もりなし）か {2}～{3} mm/min の数値にしてください", "{0}“{1}”必须是 0（不估算）或 {2} 到 {3} mm/min 之间的数", "{0} «{1}» tem de ser 0 (sem estimativa) ou um número de {2} a {3} mm/min"],
    ["{0} '{1}' must be a number from {2} to {3} mm/min", "{0} «{1}» debe ser un número de {2} a {3} mm/min", "{0} „{1}“ muss eine Zahl von {2} bis {3} mm/min sein", "{0} « {1} » doit être un nombre de {2} à {3} mm/min", "{0} «{1}» deve essere un numero da {2} a {3} mm/min", "{0}「{1}」は {2}～{3} mm/min の数値にしてください", "{0}“{1}”必须是 {2} 到 {3} mm/min 之间的数", "{0} «{1}» tem de ser um número de {2} a {3} mm/min"],
    ["{0} '{1}' must be a number from 0 to {2} mm", "{0} «{1}» debe ser un número de 0 a {2} mm", "{0} „{1}“ muss eine Zahl von 0 bis {2} mm sein", "{0} « {1} » doit être un nombre de 0 à {2} mm", "{0} «{1}» deve essere un numero da 0 a {2} mm", "{0}「{1}」は 0～{2} mm の数値にしてください", "{0}“{1}”必须是 0 到 {2} mm 之间的数", "{0} «{1}» tem de ser um número de 0 a {2} mm"],
    ["{0} '{1}' must be a number from 0 to {2} seconds", "{0} «{1}» debe ser un número de 0 a {2} segundos", "{0} „{1}“ muss eine Zahl von 0 bis {2} Sekunden sein", "{0} « {1} » doit être un nombre de 0 à {2} secondes", "{0} «{1}» deve essere un numero da 0 a {2} secondi", "{0}「{1}」は 0～{2} 秒の数値にしてください", "{0}“{1}”必须是 0 到 {2} 秒之间的数", "{0} «{1}» tem de ser um número de 0 a {2} segundos"],
    ["{0} '{1}' must be a number from 0 to {2} percent", "{0} «{1}» debe ser un número de 0 a {2} por ciento", "{0} „{1}“ muss eine Zahl von 0 bis {2} Prozent sein", "{0} « {1} » doit être un nombre de 0 à {2} pour cent", "{0} «{1}» deve essere un numero da 0 a {2} per cento", "{0}「{1}」は 0～{2} パーセントの数値にしてください", "{0}“{1}”必须是百分之 0 到 {2} 之间的数", "{0} «{1}» tem de ser um número de 0 a {2} por cento"],
    ["{0} '{1}' must be a whole number from {2} to {3}", "{0} «{1}» debe ser un número entero de {2} a {3}", "{0} „{1}“ muss eine ganze Zahl von {2} bis {3} sein", "{0} « {1} » doit être un nombre entier de {2} à {3}", "{0} «{1}» deve essere un numero intero da {2} a {3}", "{0}「{1}」は {2}～{3} の整数にしてください", "{0}“{1}”必须是 {2} 到 {3} 之间的整数", "{0} «{1}» tem de ser um número inteiro de {2} a {3}"],
    ["{0} '{1}' must be a number from {2} to {3}", "{0} «{1}» debe ser un número de {2} a {3}", "{0} „{1}“ muss eine Zahl von {2} bis {3} sein", "{0} « {1} » doit être un nombre de {2} à {3}", "{0} «{1}» deve essere un numero da {2} a {3}", "{0}「{1}」は {2}～{3} の数値にしてください", "{0}“{1}”必须是 {2} 到 {3} 之间的数", "{0} «{1}» tem de ser um número de {2} a {3}"],
    ["{0} '{1}' must be yes or no", "{0} «{1}» debe ser yes o no", "{0} „{1}“ muss yes oder no sein", "{0} « {1} » doit être yes ou no", "{0} «{1}» deve essere yes o no", "{0}「{1}」は yes か no にしてください", "{0}“{1}”必须是 yes 或 no", "{0} «{1}» tem de ser yes ou no"],
    ["{0} '{1}' must be auto, en, es, de, fr, it, ja, zh or pt", "{0} «{1}» debe ser auto, en, es, de, fr, it, ja, zh o pt", "{0} „{1}“ muss auto, en, es, de, fr, it, ja, zh oder pt sein", "{0} « {1} » doit être auto, en, es, de, fr, it, ja, zh ou pt", "{0} «{1}» deve essere auto, en, es, de, fr, it, ja, zh o pt", "{0}「{1}」は auto、en、es、de、fr、it、ja、zh、pt のいずれかにしてください", "{0}“{1}”必须是 auto、en、es、de、fr、it、ja、zh 或 pt", "{0} «{1}» tem de ser auto, en, es, de, fr, it, ja, zh ou pt"],
    ["{0} '{1}' must be 0, 90, 180 or 270", "{0} «{1}» debe ser 0, 90, 180 o 270", "{0} „{1}“ muss 0, 90, 180 oder 270 sein", "{0} « {1} » doit être 0, 90, 180 ou 270", "{0} «{1}» deve essere 0, 90, 180 o 270", "{0}「{1}」は 0、90、180、270 のいずれかにしてください", "{0}“{1}”必须是 0、90、180 或 270", "{0} «{1}» tem de ser 0, 90, 180 ou 270"],
    ["{0} '{1}' must be one of: {2}", "{0} «{1}» debe ser uno de estos: {2}", "{0} „{1}“ muss eines davon sein: {2}", "{0} « {1} » doit être l'une de ces valeurs : {2}", "{0} «{1}» deve essere uno tra: {2}", "{0}「{1}」は次のいずれかにしてください: {2}", "{0}“{1}”必须是以下之一：{2}", "{0} «{1}» tem de ser um destes: {2}"],
    ["panel_turn_deg is {0}: it must be 0, 90, 180 or 270", "panel_turn_deg es {0}: debe ser 0, 90, 180 o 270", "panel_turn_deg ist {0}: erlaubt sind 0, 90, 180 oder 270", "panel_turn_deg vaut {0} : il doit être 0, 90, 180 ou 270", "panel_turn_deg è {0}: deve essere 0, 90, 180 o 270", "panel_turn_deg は {0} です: 0、90、180、270 のいずれかにしてください", "panel_turn_deg 为 {0}：必须是 0、90、180 或 270", "panel_turn_deg é {0}: tem de ser 0, 90, 180 ou 270"],
    ["{0} is {1}: it must be from {2} to {3}", "{0} es {1}: debe estar entre {2} y {3}", "{0} ist {1}: erlaubt ist {2} bis {3}", "{0} vaut {1} : il doit aller de {2} à {3}", "{0} è {1}: deve andare da {2} a {3}", "{0} は {1} です: {2}～{3} にしてください", "{0} 为 {1}：必须在 {2} 到 {3} 之间", "{0} é {1}: tem de estar entre {2} e {3}"],
    ["a panel with {0} {1} needs {2}, the distance from a board to the next one", "un panel con {0} {1} necesita {2}, la distancia de una placa a la siguiente", "ein Nutzen mit {0} {1} braucht {2}, den Abstand von einer Platine zur nächsten", "un panneau avec {0} {1} a besoin de {2}, la distance d'une carte à la suivante", "un pannello con {0} {1} richiede {2}, la distanza da una scheda alla successiva", "{0} が {1} の面付けには、基板から次の基板までの距離 {2} が必要です", "{0} 为 {1} 的拼板需要 {2}，即一块板到下一块板的距离", "um painel com {0} {1} precisa de {2}, a distância de uma placa à seguinte"],
    ["panel_turn_center_x_mm and panel_turn_center_y_mm go together", "panel_turn_center_x_mm y panel_turn_center_y_mm van juntos", "panel_turn_center_x_mm und panel_turn_center_y_mm gehören zusammen", "panel_turn_center_x_mm et panel_turn_center_y_mm vont ensemble", "panel_turn_center_x_mm e panel_turn_center_y_mm vanno insieme", "panel_turn_center_x_mm と panel_turn_center_y_mm は両方指定してください", "panel_turn_center_x_mm 和 panel_turn_center_y_mm 必须一起给出", "panel_turn_center_x_mm e panel_turn_center_y_mm vão juntos"],
    ["the panel would have {0} openings: it must be at most {1}", "el panel tendría {0} aperturas: como mucho {1}", "der Nutzen hätte {0} Öffnungen: höchstens {1}", "le panneau aurait {0} ouvertures : {1} au plus", "il pannello avrebbe {0} aperture: al massimo {1}", "面付けの開口が {0} 個になります: 上限は {1} 個です", "拼板将有 {0} 个开孔：最多 {1} 个", "o painel teria {0} aberturas: no máximo {1}"],
    ["the panes would give more than {0} openings: windowpane_pane_mm must be larger", "la cuadrícula daría más de {0} aperturas: windowpane_pane_mm debe ser mayor", "die Felder ergäben mehr als {0} Öffnungen: windowpane_pane_mm muss größer sein", "les vitres donneraient plus de {0} ouvertures : windowpane_pane_mm doit être plus grand", "i riquadri darebbero più di {0} aperture: windowpane_pane_mm deve essere maggiore", "分割窓の開口が {0} 個を超えます: windowpane_pane_mm を大きくしてください", "分格后开孔超过 {0} 个：请增大 windowpane_pane_mm", "as quadrículas dariam mais de {0} aberturas: windowpane_pane_mm tem de ser maior"],
    ["the opening of {0} mm at ({1}) is gone after the extra reduction of its form", "la apertura de {0} mm en ({1}) desaparece con la reducción extra de su forma", "die Öffnung von {0} mm bei ({1}) verschwindet durch die zusätzliche Reduktion ihrer Form", "l'ouverture de {0} mm en ({1}) disparaît avec la réduction en plus de sa forme", "l'apertura di {0} mm in ({1}) sparisce con la riduzione in più della sua forma", "位置 ({1}) の {0} mm の開口は、その形の追加縮小でなくなります", "位于 ({1}) 的 {0} mm 开孔在其形状的额外缩小后消失", "a abertura de {0} mm em ({1}) desaparece com a redução extra da sua forma"],
    ["the sheet file and the sheet name go together (sheet_file and sheet_name)", "el archivo de chapas y el nombre de la chapa van juntos (sheet_file y sheet_name)", "die Blechdatei und der Blechname gehören zusammen (sheet_file und sheet_name)", "le fichier des tôles et le nom de la tôle vont ensemble (sheet_file et sheet_name)", "il file delle lamiere e il nome della lamiera vanno insieme (sheet_file e sheet_name)", "シートのファイルと名前は両方指定してください（sheet_file と sheet_name）", "板材文件和板材名称必须一起给出（sheet_file 和 sheet_name）", "o ficheiro de chapas e o nome da chapa vão juntos (sheet_file e sheet_name)"],
    ["the crib is empty", "la tabla está vacía", "die Tabelle ist leer", "le tableau est vide", "la tabella è vuota", "表が空です", "表格为空", "a tabela está vazia"],
    ["the crib has no '{0}' column: it is not a table of sheets (the crib exports one with export-sheets-csv)", "la tabla no tiene la columna «{0}»: no es una tabla de chapas (el almacén de herramientas la exporta con export-sheets-csv)", "die Tabelle hat keine Spalte „{0}“: es ist keine Blechtabelle (die Werkzeugverwaltung exportiert sie mit export-sheets-csv)", "le tableau n'a pas de colonne « {0} » : ce n'est pas un tableau de tôles (le magasin d'outils en exporte un avec export-sheets-csv)", "la tabella non ha la colonna «{0}»: non è una tabella di lamiere (il magazzino utensili la esporta con export-sheets-csv)", "表に「{0}」列がありません: シートの表ではありません（export-sheets-csv で書き出せます）", "表格没有“{0}”列：这不是板材表（可用 export-sheets-csv 导出）", "a tabela não tem a coluna «{0}»: não é uma tabela de chapas (o armazém de ferramentas exporta-a com export-sheets-csv)"],
    ["the crib has no '{0}' column", "la tabla no tiene la columna «{0}»", "die Tabelle hat keine Spalte „{0}“", "le tableau n'a pas de colonne « {0} »", "la tabella non ha la colonna «{0}»", "表に「{0}」列がありません", "表格没有“{0}”列", "a tabela não tem a coluna «{0}»"],
    ["the crib has no laser called '{0}'", "la tabla no tiene ningún láser llamado «{0}»", "die Tabelle hat keinen Laser namens „{0}“", "le tableau n'a pas de laser nommé « {0} »", "la tabella non ha un laser chiamato «{0}»", "表に「{0}」というレーザーはありません", "表格中没有名为“{0}”的激光器", "a tabela não tem nenhum laser chamado «{0}»"],
    ["the crib has no sheet called '{0}'", "la tabla no tiene ninguna chapa llamada «{0}»", "die Tabelle hat kein Blech namens „{0}“", "le tableau n'a pas de tôle nommée « {0} »", "la tabella non ha una lamiera chiamata «{0}»", "表に「{0}」というシートはありません", "表格中没有名为“{0}”的板材", "a tabela não tem nenhuma chapa chamada «{0}»"],
    ["the crib has more than {0} rows", "la tabla tiene más de {0} filas", "die Tabelle hat mehr als {0} Zeilen", "le tableau a plus de {0} lignes", "la tabella ha più di {0} righe", "表の行数が {0} を超えています", "表格超过 {0} 行", "a tabela tem mais de {0} linhas"],
    ["a quote mark in the crib is never closed", "en la tabla hay unas comillas sin cerrar", "ein Anführungszeichen der Tabelle wird nie geschlossen", "un guillemet du tableau n'est jamais fermé", "nella tabella c'è una virgoletta mai chiusa", "表の引用符が閉じられていません", "表格中有未闭合的引号", "há aspas por fechar na tabela"],
    ["row {0} of the crib has {1} cells, fewer than its header", "la fila {0} de la tabla tiene {1} celdas, menos que la cabecera", "Zeile {0} der Tabelle hat {1} Zellen, weniger als die Kopfzeile", "la ligne {0} du tableau a {1} cellules, moins que l'en-tête", "la riga {0} della tabella ha {1} celle, meno dell'intestazione", "表の {0} 行目のセルは {1} 個で、見出しより少なくなっています", "表格第 {0} 行只有 {1} 个单元格，少于表头", "a linha {0} da tabela tem {1} células, menos do que o cabeçalho"],
    ["row {0} of the crib: the kind is '{1}', not 'sheet'", "fila {0} de la tabla: el tipo es «{1}», no «sheet»", "Zeile {0} der Tabelle: die Art ist „{1}“, nicht „sheet“", "ligne {0} du tableau : le type est « {1} », pas « sheet »", "riga {0} della tabella: il tipo è «{1}», non «sheet»", "表の {0} 行目: 種類が「sheet」ではなく「{1}」です", "表格第 {0} 行：类型是“{1}”，不是“sheet”", "linha {0} da tabela: o tipo é «{1}», não «sheet»"],
    ["row {0} of the crib: the name of a sheet must have text and no control character", "fila {0} de la tabla: el nombre de una chapa debe tener texto y ningún carácter de control", "Zeile {0} der Tabelle: der Name eines Blechs braucht Text und kein Steuerzeichen", "ligne {0} du tableau : le nom d'une tôle doit contenir du texte et aucun caractère de contrôle", "riga {0} della tabella: il nome di una lamiera deve avere del testo e nessun carattere di controllo", "表の {0} 行目: シート名には文字が必要で、制御文字は使えません", "表格第 {0} 行：板材名称必须有文字且不含控制字符", "linha {0} da tabela: o nome de uma chapa tem de ter texto e nenhum carácter de controlo"],
    ["row {0} of the crib: the sheet '{1}' is already in the table", "fila {0} de la tabla: la chapa «{1}» ya está en la tabla", "Zeile {0} der Tabelle: das Blech „{1}“ steht schon in der Tabelle", "ligne {0} du tableau : la tôle « {1} » est déjà dans le tableau", "riga {0} della tabella: la lamiera «{1}» è già nella tabella", "表の {0} 行目: シート「{1}」はすでに表にあります", "表格第 {0} 行：板材“{1}”已在表中", "linha {0} da tabela: a chapa «{1}» já está na tabela"],
    ["row {0} of the crib: the material of '{1}' has a control character", "fila {0} de la tabla: el material de «{1}» tiene un carácter de control", "Zeile {0} der Tabelle: das Material von „{1}“ enthält ein Steuerzeichen", "ligne {0} du tableau : le matériau de « {1} » contient un caractère de contrôle", "riga {0} della tabella: il materiale di «{1}» ha un carattere di controllo", "表の {0} 行目: 「{1}」の材質に制御文字があります", "表格第 {0} 行：“{1}”的材料含控制字符", "linha {0} da tabela: o material de «{1}» tem um carácter de controlo"],
    ["row {0} of the crib: {1} of the sheet '{2}' is not a number", "fila {0} de la tabla: {1} de la chapa «{2}» no es un número", "Zeile {0} der Tabelle: {1} des Blechs „{2}“ ist keine Zahl", "ligne {0} du tableau : {1} de la tôle « {2} » n'est pas un nombre", "riga {0} della tabella: {1} della lamiera «{2}» non è un numero", "表の {0} 行目: シート「{2}」の {1} が数値ではありません", "表格第 {0} 行：板材“{2}”的 {1} 不是数字", "linha {0} da tabela: {1} da chapa «{2}» não é um número"],
    ["row {0} of the crib: {1} of the sheet '{2}' is {3}: it must be more than 0 and at most {4}", "fila {0} de la tabla: {1} de la chapa «{2}» es {3}: debe ser mayor que 0 y como mucho {4}", "Zeile {0} der Tabelle: {1} des Blechs „{2}“ ist {3}: mehr als 0 und höchstens {4}", "ligne {0} du tableau : {1} de la tôle « {2} » vaut {3} : plus de 0 et au plus {4}", "riga {0} della tabella: {1} della lamiera «{2}» è {3}: deve essere maggiore di 0 e al massimo {4}", "表の {0} 行目: シート「{2}」の {1} は {3} です: 0 より大きく {4} 以下にしてください", "表格第 {0} 行：板材“{2}”的 {1} 为 {3}：必须大于 0 且不超过 {4}", "linha {0} da tabela: {1} da chapa «{2}» é {3}: tem de ser mais de 0 e no máximo {4}"],
    ["row {0} of the crib: {1} of the sheet '{2}' is {3}: it must be from 0 to {4}", "fila {0} de la tabla: {1} de la chapa «{2}» es {3}: debe estar entre 0 y {4}", "Zeile {0} der Tabelle: {1} des Blechs „{2}“ ist {3}: erlaubt ist 0 bis {4}", "ligne {0} du tableau : {1} de la tôle « {2} » vaut {3} : de 0 à {4}", "riga {0} della tabella: {1} della lamiera «{2}» è {3}: deve andare da 0 a {4}", "表の {0} 行目: シート「{2}」の {1} は {3} です: 0～{4} にしてください", "表格第 {0} 行：板材“{2}”的 {1} 为 {3}：必须在 0 到 {4} 之间", "linha {0} da tabela: {1} da chapa «{2}» é {3}: tem de estar entre 0 e {4}"],
    ["the sheet '{0}' asks for {1} {2}: this program takes a limit from {3} to {4}", "la chapa «{0}» pide {1} {2}: este programa admite un límite de {3} a {4}", "das Blech „{0}“ verlangt {1} {2}: dieses Programm nimmt eine Grenze von {3} bis {4}", "la tôle « {0} » demande {1} {2} : ce programme accepte une limite de {3} à {4}", "la lamiera «{0}» chiede {1} {2}: questo programma accetta un limite da {3} a {4}", "シート「{0}」は {1} {2} を指定しています: このプログラムの限度は {3}～{4} です", "板材“{0}”要求 {1} {2}：本程序的限值范围为 {3} 到 {4}", "a chapa «{0}» pede {1} {2}: este programa aceita um limite de {3} a {4}"],
    ["{0} bytes is over the limit of {1} bytes for a crib", "{0} bytes superan el límite de {1} bytes de una tabla", "{0} Byte überschreiten die Grenze von {1} Byte für eine Tabelle", "{0} octets dépassent la limite de {1} octets pour un tableau", "{0} byte superano il limite di {1} byte per una tabella", "{0} バイトは表の上限 {1} バイトを超えています", "{0} 字节超过表格上限 {1} 字节", "{0} bytes excedem o limite de {1} bytes de uma tabela"],
    ["the crib is not UTF-8 text", "la tabla no es texto UTF-8", "die Tabelle ist kein UTF-8-Text", "le tableau n'est pas un texte UTF-8", "la tabella non è un testo UTF-8", "表が UTF-8 のテキストではありません", "表格不是 UTF-8 文本", "a tabela não é texto UTF-8"],
    ["has no pads to turn into openings", "no tiene pads que convertir en aperturas", "hat keine Pads, aus denen Öffnungen werden können", "n'a aucune pastille à transformer en ouverture", "non ha pad da trasformare in aperture", "開口にできるパッドがありません", "没有可做成开孔的焊盘", "não tem pads para transformar em aberturas"],
];

/// The values of the places of `english` in `text`, when the text is that sentence.
fn values<'a>(english: &str, text: &'a str) -> Option<[&'a str; 8]> {
    let mut found = [""; 8];
    let mut rest = text;
    let mut pattern = english;
    let mut place: Option<usize> = None;
    loop {
        let (literal, after) = match pattern.find('{') {
            Some(at) => (&pattern[..at], Some(&pattern[at + 1..])),
            None => (pattern, None),
        };
        match place {
            None => rest = rest.strip_prefix(literal)?,
            // the last place takes what is left before the ending
            Some(k) if after.is_none() => {
                found[k] = if literal.is_empty() {
                    std::mem::take(&mut rest)
                } else {
                    let value = rest.strip_suffix(literal)?;
                    rest = "";
                    value
                };
            }
            Some(k) => {
                let at = rest.find(literal)?;
                found[k] = &rest[..at];
                rest = &rest[at + literal.len()..];
            }
        }
        let Some(after) = after else {
            // a sentence that begins with a value does not swallow the name of the file that stands before the reason
            let swallowed = english.starts_with('{') && found[0].contains(": ");
            return (rest.is_empty() && !swallowed).then_some(found);
        };
        let (number, tail) = after.split_once('}')?;
        place = Some(number.parse().ok()?);
        pattern = tail;
    }
}

fn sentence(text: &str, lang: Lang) -> Option<String> {
    let (n, found) = SENTENCES
        .iter()
        .enumerate()
        .find_map(|(n, words)| values(words[0], text).map(|found| (n, found)))?;
    let inner = (n == AT_LINE).then(|| say(found[1], lang));
    let mut found = found;
    if let Some(inner) = &inner {
        found[1] = inner;
    }
    Some(fill(lang.pick(&SENTENCES[n]), &found))
}

/// A reason in `lang`. What stands before it (the name of a file) is kept as it is, and a reason that is not known comes back unchanged.
pub fn say(reason: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return reason.to_string();
    }
    if let Some(said) = sentence(reason, lang) {
        return said;
    }
    reason
        .match_indices(": ")
        .find_map(|(at, _)| {
            sentence(&reason[at + 2..], lang).map(|said| format!("{}: {said}", &reason[..at]))
        })
        .unwrap_or_else(|| reason.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use crate::crib::{kerf_from_crib, sheets_from_crib};
    use crate::profile::{Material, Profile};

    #[test]
    fn every_sentence_has_the_eight_languages_and_the_same_places() {
        assert_eq!(eh3d_i18n::check_table(SENTENCES), Ok(()));
    }

    #[test]
    fn the_reasons_the_program_writes_are_said_in_every_language() {
        let mut profile = Profile::of(Material::Mylar);
        profile.thickness_mm = 9.0;
        let mut reasons: Vec<String> = [
            "nonsense",
            "nothing = 1",
            "smax = 1\nsmax = 2",
            "sheet_file =",
            "rapid_mm_min = 5",
            "feed_mm_min = 0",
            "lead_in_mm = 9",
            "laser_wait_s = 99",
            "compare_min_open_percent = 200",
            "smax = 1.5",
            "min_aspect = 99",
            "unite_flash_shapes = maybe",
            "language = xx",
            "panel_turn_deg = 45",
            "panel_turn_every = never",
            "server_retries_wrong = 1",
        ]
        .iter()
        .map(|text| config::parse(text).unwrap_err())
        .collect();
        reasons.push(profile.validate().unwrap_err());
        reasons.push(sheets_from_crib("").unwrap_err());
        reasons.push(sheets_from_crib("name\n\"x\n").unwrap_err());
        reasons.push(sheets_from_crib("name,kind,material\n").unwrap_err());
        reasons.push(kerf_from_crib("name,kind,diameter_mm\n", "red").unwrap_err());
        for english in reasons {
            assert_eq!(say(&english, Lang::En), english);
            for lang in Lang::ALL.into_iter().skip(1) {
                let said = say(&english, lang);
                assert_ne!(said, english, "{}", lang.code());
                assert!(!said.contains(" must be "), "{}: {said}", lang.code());
                assert!(!said.contains('{'), "{}: {said}", lang.code());
            }
        }
    }

    #[test]
    fn the_values_and_the_name_of_the_file_are_kept() {
        assert_eq!(
            say(
                "C:\\x\\stencil.cfg: line 3: smax '1.5' must be a whole number from 1 to 100000",
                Lang::Es
            ),
            "C:\\x\\stencil.cfg: línea 3: smax «1.5» debe ser un número entero de 1 a 100000"
        );
        assert_eq!(say("os error 2", Lang::Es), "os error 2");
    }
}

<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Pochoirs de pâte à braser depuis la couche de pâte : ouvertures, contrôle des rapports et trajets de découpe

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-stencilcam`) avec 403 tests exécutés sur un ordinateur : transforme les pastilles d'une couche de pâte en ouvertures de pochoir (réduites, arrondies, compensées du kerf du laser et vérifiées pour la libération de la pâte) et les écrit en G-code ou HP-GL. Il a une fenêtre (compilée avec `--features gui`) qui ouvre une couche de pâte et dessine les pastilles et les trajets de coupe, et cette fenêtre a été vue sur un écran ; il n'a pas été essayé sur une machine et n'a pas été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.2.7` |
| Maturité | Fonctionnel |
| Tests | 403 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | transforme les pastilles d'une couche de pâte en ouvertures de pochoir (réduites, arrondies, compensées du kerf du laser et vérifiées pour la libération de la pâte) et les écrit en G-code ou HP-GL ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-stencilcam` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 403 tests passent (`cargo test`), avec des cas normaux, des cas limites et des entrées abîmées, et un laser simulé avec une liaison qui perd et abîme des lignes au hasard (avec graine), renvois, arrêt sûr et reprise. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`) : ouvrir ou déposer une couche de pâte, choisir le matériau, modifier les paramètres, voir les pastilles et les trajets de coupe (en rouge les ouvertures qui ne libéreront pas la pâte), zoom et déplacement, exporter ; sa logique est testée, mais elle n'a pas encore été vue sur un écran. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Les ouvertures** (`src/openings.rs`) : chaque pastille flashée dans la couche de pâte (rectangulaire, ronde ou oblongue, en millimètres quelles que soient les unités du fichier) est une ouverture ; elle est réduite du pourcentage du matériau et la ligne de coupe est rendue plus petite du kerf du laser pour que le trou ait la taille demandée. Un pochoir pour la face inférieure peut être inversé en miroir.
* **Les rapports** (`src/openings.rs`) : le rapport d'aspect (le petit côté sur l'épaisseur de la feuille, au moins 1,5) et le rapport de surface (la surface de l'ouverture sur celle de ses parois, au moins 0,66) disent si la pâte quittera l'ouverture ; une ouverture qui échoue est signalée avec sa position et `convert` refuse d'écrire tant qu'on ne l'a pas regardée (ou `--force`).
* **Les trajets** (`src/output.rs`, `src/profile.rs`) : rectangles arrondis, cercles et oblongs en trajets fermés dans l'ordre d'un parcours au plus proche ; G-code pour un laser à puissance constante, éteint pendant les déplacements, ou HP-GL à 40 unités au millimètre ; profils Mylar, Kapton et acier avec épaisseur, réduction, rayon de coin et kerf comme points de départ.
* **Un pochoir incomplet n'est pas écrit :** `convert` refuse d'écrire le fichier quand la couche a des pastilles, des pistes ou des régions qui ne peuvent pas devenir des ouvertures (une région avec un trou ou un contour trop long et, avec `polygon_openings = no`, un polygone, une région qui n'est pas un rectangle ou une piste en biais), sauf avec `--force`. Sans aucune ouverture, `convert` n'écrit aucun fichier et se termine avec 1, même avec `--force`.
* **Une couche peut-être coupée n'est pas écrite :** `convert` refuse aussi d'écrire quand le lecteur doute que les formes soient toute la couche ou aient sa taille (pas de commande de fin, unités supposées ou peut-être en pouces), sauf avec `--force` ; la fenêtre refuse de la même façon et n'écrit que si la case pour écrire quand même est cochée.
* **La couche est lue depuis ses octets :** `--max-bytes N` refuse un fichier au-dessus de la limite (256 MiB par défaut) ; le texte qui n'est pas en UTF-8 est lu comme du Latin-1 avec un avertissement. Les avertissements et erreurs du lecteur sont affichés avec leur code stable et `--hide CODE[,CODE]` omet les avis de ces codes ; une erreur du lecteur compte comme une partie perdue de la couche, donc `convert` refuse sauf avec `--force`. Les ouvertures viennent de la couche telle qu'EH3D-GERBERVIEWER la compose : toutes les copies d'un step and repeat, la polarité claire retranchée, les ouvertures de bloc à chaque flash et les ouvertures avec leurs trous et leurs coins. Une pastille qui garde un trou, ou dont la forme n'est ni un rectangle, ni un cercle, ni un oblong, n'est pas une ouverture, et ce qui n'a pas pu être composé est une note, donc `convert` refuse d'écrire sauf avec `--force`. `--arc-tolerance MM` fixe la précision des arcs, et le refus d'un fichier trop grand est écrit dans la langue du réglage `language` (celle du système par défaut). Une couche avec deux unités différentes, un second format différent ou un mot écrit deux fois dans un bloc (`units-conflict`, `format-redefined`, `word-repeated`) est refusée de la même façon, et la fenêtre montre aussi ces lignes.
* **La fenêtre avertit d'une couche dont elle doute :** quand le lecteur dit que la couche peut être coupée ou dans d'autres unités (pas de commande de fin, unités supposées, peut-être des pouces), ou que le fichier dit avec `.FileFunction` qu'il n'est pas une couche de pâte, un avertissement reste dans la barre d'état de la fenêtre ; le pochoir est tout de même calculé. `check` termine déjà une telle couche comme non concluante.
* **Une pastille, une ouverture :** une pastille qu'un seul flash d'une macro dessine avec plusieurs formes (par exemple le rectangle arrondi écrit comme un polygone, quatre cercles et quatre lignes) est réunie en une seule ouverture avant le rétrécissement, la réduction et le trait de coupe, et les coins de la pastille les suivent. Les formes d'un flash qui ne se touchent pas restent des ouvertures séparées et deux flashs ne sont jamais réunis ; une réunion qui laisse un trou, qui n'est ni un rectangle, ni un rectangle arrondi, ni un oblong, ni un cercle aux côtés parallèles aux axes, ou qui ne peut pas être faite de façon sûre est signalée et rien n'est ouvert pour elle. `unite_flash_shapes = no` dans `stencil.cfg` fait une ouverture de chaque forme, réduite séparément. Essayé sur des couches synthétiques seulement.

## 🧩 Rôle dans EH3D

EH3D-STENCILCAM est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque et ligne de commande et, compilé avec `--features gui`, comme fenêtre avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-STENCILCAM : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## 🖼️ Captures d'écran

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="La fenêtre avec la couche de pâte d'exemple" width="100%">
</p>

<p align="center"><em>La fenêtre avec la couche de pâte d'exemple : les pastilles, le tracé de coupe de chaque ouverture et l'ouverture qui ne libérera pas la pâte, avec son avis en bas.</em></p>

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-stencilcam` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Ligne de commande stricte :** une option mal écrite (`--powr`) ou un mot en trop est une erreur qui la nomme, et non quelque chose d'ignoré ; sinon le programme ferait sa sortie avec les valeurs par défaut.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Le programme du laser n'est jamais écrit à moitié :** le fichier de G-code ou de HP-GL est écrit, en ligne de commande comme dans la fenêtre, dans un fichier temporaire à côté du vrai puis renommé par-dessus, de sorte qu'une coupure ou un disque plein laisse l'ancien fichier intact et non un programme qui s'arrête au milieu d'une découpe. En cas d'échec, le fichier temporaire est supprimé et l'erreur commence par le code `file_unwritable` et le nom du fichier.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Le G-code porte l'en-tête standard et un ordre plus rapide :** le fichier commence par des lignes de commentaire pour le générateur, les unités et la couche avec son SHA-256, un rectangle à angles vifs n'a pas de points répétés, et l'ordre des découpes est trouvé avec une grille, si bien que cent mille ouvertures sont ordonnées en un instant.
* **Une attente après l'allumage du laser :** `--laser-wait SECONDES` écrit une attente `G4` après chaque `M3` pour que le laser soit à sa puissance avant que la tête ne bouge (0 par défaut : pas d'attente) ; les tests relisent le G-code avec le lecteur de la suite et ne trouvent aucun avertissement ni aucune coupe laser éteint. `--rapid MM_MIN` (ou `rapid_mm_min` dans `stencil.cfg`, de 100 à 100000, 0 par défaut : pas d'estimation) est la vitesse des déplacements laser éteint : `convert` affiche alors le temps estimé du travail en G-code (coupe, attente du laser et déplacements ; l'accélération de la machine n'est pas comptée).
* **Le matériau et ses valeurs :** `--material mylar|kapton|steel` choisit le profil et `--thickness MM`, `--shrink PERCENT`, `--radius MM` et `--kerf MM` remplacent l'une de ses valeurs ; `--mirror` fait le pochoir de la face inférieure.
* **Placer le pochoir sur la feuille :** `--origin X,Y` amène le coin inférieur gauche des ouvertures en X,Y et `--bed LARGEUR,HAUTEUR` refuse d'écrire quand la tête sortirait de la table, avec un point d'un contour ou, en G-code, avec le début d'une amorce d'entrée ou la fin d'une amorce de sortie ; sans elles, les coordonnées de la carte sont utilisées telles quelles. La fenêtre écrit le programme que `convert` écrit avec les mêmes valeurs : elle a parmi ses paramètres les amorces (aussi par forme), l'attente du laser, les passes, l'origine et la table, et laisse de côté une ouverture répétée au même endroit.
* **Un tronçon droit d'entrée et de sortie sur chaque coupe :** le G-code commence et termine chaque contour par une droite située à l'intérieur de l'ouverture, sur la partie qui tombe, de sorte que la brûlure du début et de la fin n'est jamais sur le bord ni sur la feuille conservée (0,3 mm chacun par défaut, `--lead-in MM`, `--lead-out MM` ou `lead_in_mm` et `lead_out_mm` dans `stencil.cfg` ; 0 n'en écrit aucun et le programme est celui écrit sans tronçons). La droite part du premier point du contour suivant la bissectrice de son angle et ne dépasse jamais le milieu de l'ouverture. Le laser reste éteint pendant que la tête se rend au début de l'entrée, s'allume là (et attend, si on le demande) et s'éteint à la fin de la sortie. Aucun tronçon n'est écrit en HP-GL.
* **Entrée et sortie selon la forme :** une ouverture ronde et une ouverture rectangulaire peuvent avoir leur propre entrée et sortie (`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM` ou `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` dans `stencil.cfg`, de 0 à 5 mm) ; celle qui n'est pas donnée est la générale `--lead-in` ou `--lead-out`, et une ouverture oblongue utilise toujours les générales. L'estimation du temps compte celles de chaque forme. Voir `docs/leads-by-form.md`.
* **Ce qui est refusé sans demande expresse :** une couche dont le fichier dit qu'elle n'est pas de la pâte, un dessin peut-être coupé ou sans unité et une ouverture à l'intérieur d'une autre ne sont pas écrits sans `--force` (la case « écrire quand même » de la fenêtre), et `check` ne les accepte pas ; une pâte inférieure sans `--mirror`, ou supérieure avec, est signalée. Un fichier qui n'est pas un programme de cet outil n'est remplacé qu'avec `--overwrite`, et jamais une couche ou un fichier de perçage d'une carte. La case et le miroir de la fenêtre ne passent pas à la couche suivante.
* **Un dessin en entrée, et la vitesse, l'échelle du laser et les passes dans `stencil.cfg` :** un fichier se terminant par `.dxf` est lu comme un dessin (les cercles deviennent des ouvertures rondes et les rectangles fermés aux côtés sur les axes des ouvertures rectangulaires ; l'unité du dessin est lue et toute autre entité est une note, si bien que `convert` refuse d'écrire sans `--force`) ; `--feed`, `--smax` et `--passes` (`feed_mm_min`, `smax` et `passes` dans le fichier ; 600 mm/min, 1000 et une passe par défaut) fixent la vitesse de coupe, le haut de l'échelle de puissance du laser et le nombre de fois que chaque contour est coupé. Testé seulement sur ordinateur : rien n'a été coupé sur un laser.
* **Ponts étroits, ouvertures répétées et la pâte dans `check` :** `--min-web MM` (ou `min_web_mm` dans `stencil.cfg`, de 0 à 5 mm, 0,1 par défaut, 0 pour ne rien signaler) signale, dans `check` et dans `convert`, deux ouvertures dont le pont (la feuille qui reste entre elles) est plus étroit, ou qui se touchent ou se chevauchent, et n'arrête jamais `convert` ; deux ouvertures de même forme, taille et place ne font qu'un trou, la seconde est donc écartée avec une note au lieu d'être découpée deux fois ; `check` affiche combien d'ouvertures il y a de chaque forme et la pâte qu'elles contiennent (en microlitres) et `check --json` affiche cela et le reste du résultat sous la forme d'un seul objet JSON pour d'autres programmes. Testé uniquement sur un ordinateur.
* **La feuille du magasin d'outils :** `--sheet-file FEUILLES.csv --sheet NOM` (ou `sheet_file` et `sheet_name` dans `stencil.cfg`) prend une feuille de la table des feuilles qu'exporte le magasin d'outils (`export-sheets-csv`) : son épaisseur, sa réduction de chaque ouverture par côté, sa largeur de coupe (une largeur de 0 prend la largeur du faisceau du laser de `--crib`) et ses limites de rapport remplacent celles du matériau. Les colonnes sont trouvées par leur nom, le fichier est lu avec une limite de taille (1 Mio) et de lignes, chaque défaut nomme sa ligne, et la ligne de commande l'emporte sur la feuille, la feuille sur le fichier de réglages. Aucun chiffre n'est une valeur par défaut de ce programme : une limite de 0 n'en donne aucune. La fenêtre montre la feuille choisie.
* **Un dessin en sortie :** `convert COUCHE SORTIE.dxf` écrit les ouvertures telles que le pochoir les a, cercles et rectangles en millimètres, de sorte que ce même programme les relit ; une ouverture oblongue est refusée sauf si `--force` la laisse de côté, et un fichier existant n'est jamais remplacé sauf avec `--overwrite` (`--create`, la valeur par défaut, le refuse). Une pastille à coins arrondis ne peut pas non plus être dessinée et est traitée comme un oblong. Les polygones (`polygon_openings`) sont écrits ensuite comme des polylignes fermées de leurs coins, et un dessin qui contient une telle polyligne est relu comme un polygone.
* **La fenêtre lit `stencil.cfg`, avertit des ponts étroits et dessine :** elle lit le fichier de réglages comme `--config` (le bouton *Fichier de réglages...*, un fichier `.cfg` déposé sur elle ou `gui --config FICHIER`), avec les mêmes plages et refus, la feuille qu'il nomme et la durée estimée ; elle montre les paires d'ouvertures dont le pont est plus étroit que `min_web_mm` ; et un nom finissant par `.dxf` reçoit le dessin que `convert` écrit, jamais par-dessus un fichier existant.
* **Réductions, vitres, panneau et comparaison :** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm` (`--extra-reduction-round`, `-rect`, `-obround`) retirent plus ou moins de chaque côté des ouvertures d'une forme ; `windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm` (`--windowpane-min`, `--windowpane-pane`, `--windowpane-web`) divisent un grand rectangle en vitres pour qu'un plot thermique ne soit pas un seul trou ; `panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm` (`--panel CxR`, `--panel-pitch X,Y`) répètent la carte. Tout est désactivé par défaut, se règle dans `stencil.cfg` et la fenêtre le suit aussi. `compare LAYER.gtp STENCIL.dxf` dit quels plots n'ont pas d'ouverture, quelles ouvertures ne sont sur aucun plot ou le dépassent (`compare_tolerance_mm`, `--tolerance`) et quelle part de la surface des plots est ouverte. Essayé sur un ordinateur seulement : aucune pâte n'a été imprimée. Les cartes d'un panneau peuvent être tournées : `panel_turn_deg` (`--panel-turn`), `panel_turn_every` (`--panel-turn-every` : all, columns, rows, checker) et `panel_turn_center_x_mm`, `panel_turn_center_y_mm` (`--panel-turn-center X,Y`). La fenêtre a un champ pour chacune de ces valeurs, et le contrôle des ponts étroits couvre aussi les polygones. `compare` finit aussi avec 1 quand une pastille est moins ouverte que `compare_min_open_percent` (40 par défaut, 0 sans minimum). La sortie de `convert` est choisie par son extension : `.nc`, `.ngc`, `.gcode`, `.gc`, `.tap`, `.cnc`, `.txt` ou aucune pour le G-code, `.plt`, `.hpgl`, `.hp` ou `.hgl` pour un tracé et `.dxf` pour un dessin ; toute autre est refusée.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La bibliothèque est `eh3d_stencilcam` (`use eh3d_stencilcam::...`) ; la ligne de commande est `eh3d-stencilcam`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul. Rien ne passe par le réseau sauf si le mode serveur est demandé (voir Configuration).

La seule autre connexion est l'avis de nouvelle version de la fenêtre (**M'informer des nouvelles versions**, désactivé tant que vous ne l'activez pas) : au plus une fois par jour, il demande à GitHub la dernière publication et vérifie son enregistrement signé ; il ne télécharge et n'installe rien et n'envoie rien sur vous ni sur vos fichiers.

```text
eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt|OUT.dxf [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--force] [--create | --overwrite] [--to-server]
eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--json [--to-server]]
eh3d-stencilcam project info FILE.eh3d
eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]
eh3d-stencilcam config
eh3d-stencilcam server [status] [--config FILE]
eh3d-stencilcam [gui] [LAYER.gtp]
eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
convert and check also take [--max-bytes N] [--hide CODE[,CODE]] [--arc-tolerance MM] [--polygons | --no-polygons]
eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]
convert and check also take [--extra-reduction-round|rect|obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every WHICH] [--panel-turn-center X,Y]
```

**Le projet de la suite.** Un fichier `.eh3d` contient une branche par programme. `project info FICHIER.eh3d` montre les couches du travail (la branche `manufacturing/`, un paquet `.eh3dproj`) et les pochoirs gardés dans le projet ; `project convert FICHIER.eh3d [--layer NOM] [--plt]` transforme chaque couche de pâte du travail (ou celle nommée) en pochoir, avec les mêmes options et les mêmes refus que `convert`, et le garde uniquement dans la branche `stencilcam/`, avec une copie de la couche et le contenu de la branche d'où elle vient. Si le travail change ensuite, `project info` signale que les pochoirs sont périmés et se termine avec 1. Dans la fenêtre, un `.eh3d` déposé ouvre les couches de pâte de son travail (la face du dessus et celle du dessous se choisissent dans une liste) et le pochoir est enregistré dans le projet, et une table de feuilles (`.csv`, déposée ou ouverte par son bouton) propose ses feuilles dans une liste. Quand l'enregistrement retirerait une signature du projet ou de sa branche, la fenêtre demande d'abord et n'écrit rien sans accord. La fenêtre n'écrit pas par-dessus un projet qu'un autre programme a enregistré depuis qu'il y a été ouvert ou enregistré, même s'il l'a été pendant qu'une question attendait : elle le dit et propose de relire le projet (avec la même couche si le travail l'a encore), d'en enregistrer une copie sous un autre nom avec le pochoir, ou de fermer. La commande `project convert` le vérifie aussi : si un autre programme enregistre le projet pendant la préparation des pochoirs, rien n'est écrit par-dessus.

## ⚙️ Configuration

Un petit fichier de réglages, `stencil.cfg` (`clé = valeur`, un par ligne, `#` commence un commentaire), contient ce qui mérite d'être ajusté : `lead_in_mm` et `lead_out_mm`, la longueur du tronçon droit d'entrée avant chaque contour et de sortie après (0,3 mm par défaut, de 0 à 5 ; 0 n'en écrit aucun), et `laser_wait_s`, l'attente après l'allumage du laser (0 par défaut, jusqu'à 60). `eh3d-stencilcam config` affiche le fichier avec chaque valeur par défaut (`examples/stencil.cfg` est ce fichier) et `--config FICHIER` en lit un ; `--lead-in MM`, `--lead-out MM` et `--laser-wait SECONDES` donnent les mêmes réglages sur la ligne de commande et l'emportent sur le fichier. Une clé inconnue, répétée ou hors de sa plage est une erreur qui indique sa ligne. Le reste est donné en arguments de la ligne de commande (voir Interfaces) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-stencilcam help`). Les limites fixes sont des constantes nommées dans le code, couvertes par des tests. `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` (avec les options `--lead-in-round`, `--lead-out-round`, `--lead-in-rect` et `--lead-out-rect`) donnent l'entrée et la sortie des ouvertures rondes et des ouvertures rectangulaires ; dans le fichier elles figurent en commentaires et, si elles ne sont pas données, on utilise les générales `lead_in_mm` et `lead_out_mm`. `min_web_mm` (avec `--min-web`) est le pont le plus étroit entre deux ouvertures qui n'est pas signalé (0,1 mm par défaut, de 0 à 5 ; 0 ne signale rien). `min_aspect` et `min_area` (avec `--min-aspect` et `--min-area`) sont les limites de rapport en dessous desquelles une ouverture ne libère pas la pâte (1,5 et 0,66 par défaut), et `region_fit_percent` (avec `--region-fit`, 0 par défaut, jusqu'à 20) ouvre comme ce rectangle une région qui remplit presque tout son rectangle, comme une pastille aux coins coupés. `--crib FICHIER.csv --crib-laser NOM` prend la largeur de coupe d'un outil laser du CSV qu'exporte le gestionnaire d'outils. Une vérification qui n'est pas réussie se termine par le code 1, et une erreur dans ce qui était demandé (une commande, une option ou un réglage inconnus, une valeur absurde ou quelque chose qui manque) par le code 2. `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) et `compose_max_cuts` (100000) disent comment une couche est composée avant de créer les ouvertures ; avec `compose_layers = no`, ou au-delà d'une limite, ce qui n'est pas dessiné est une note. `unite_flash_shapes` (yes) réunit les formes d'un même flash d'une macro en une seule ouverture avant de la réduire. `polygon_openings` (yes, avec `--polygons` et `--no-polygons`) ouvre une région qui n'est pas un rectangle et une piste en biais en suivant leur contour, avec des angles vifs ; `check` mesure leurs rapports de pâte avec leur largeur minimale, leur aire et leur bord, la fenêtre les montre et les découpe, et `convert` les écrit en G-code, en HP-GL ou en dessin (une polyligne fermée de leurs coins). `polygon_openings = no` les laisse de côté et le dit. `check` est aussi non concluant, et se termine par 1, quand il ne trouve rien mais n'a pas pu vérifier une partie de la couche (une forme qui ne peut pas devenir une ouverture, des erreurs du lecteur, un fichier peut-être tronqué ou en d'autres unités, aucune ouverture) : ce n'est pas une réussite. `inconclusive_exit_zero = yes` termine une telle vérification avec 0, et la sortie le dit toujours.

**Mode serveur.** `convert --to-server` conserve sur le serveur EH3D, comme artefact, le G-code (ou le tracé HP-GL) qu'il vient d'écrire, avec les valeurs de la découpe, et `check --json --to-server` conserve le résultat du contrôle, pour que les autres programmes de la suite les trouvent là. La liaison est le client unique de la suite (`eh3d-serverclient` d'EH3D-COMMON) et ses clés se trouvent dans le fichier de réglages : `server_address` (`host:port` ; vide signifie désactivé), `server_token` (en écriture seule, jamais affiché), `server_machine`, `server_timeout_s` (1 à 120, 15 par défaut), `server_retries` (0 à 5, 2 par défaut), `server_mdns` (`off` par défaut) et `server_max_answer_mib` (1 à 256, 8 par défaut). Les refus du serveur sont expliqués par leur code dans la langue du réglage `language` (`auto` par défaut, celle du système, ou `en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`), qui donne aussi la langue des refus traduits de la commande et celle de la fenêtre quand le fichier est lu ; choisissez-la sous Windows, où le système n'en indique généralement aucune. `eh3d-stencilcam server status --config FILE` affiche les réglages (le jeton sous la forme `***`) et la réponse du serveur. Rien n'est envoyé sans adresse et le travail local ne dépend jamais du serveur.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.89 ou plus récente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 403 tests (`cargo test`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

### Téléchargements

Chaque version contient le programme avec sa fenêtre pour Windows (64 et 32 bits) et Linux (64 bits), sous la forme `<nom>-<version>-<système>.zip` (Windows) ou `.tar.gz` avec le programme, la licence, le lisez-moi, l'icône et les exemples. Les fichiers sont construits par GitHub Actions, listés avec leur SHA-256 dans `eh3d-release.json` et signés avec la clé d'EH3D. Pour vérifier un téléchargement, comparez son empreinte avec le fichier `.sha256` qui l'accompagne (`sha256sum -c`) et vérifiez sa signature avec le fichier `.sig` qui l'accompagne (`ssh-keygen -Y verify`). Chaque version a aussi un fichier `SHA256SUMS` avec le SHA-256 de tous ses fichiers (`sha256sum -c --ignore-missing SHA256SUMS`) ; les versions publiées avant l'ajout de ce fichier ne l'ont pas.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-STENCILCAM" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              les arguments de la ligne de commande, le même fichier dans chaque petit utilitaire
│   ├── compare.rs                               un dessin d'ouvertures face à la couche de pâte
│   ├── config.rs                                le fichier de réglages : l'entrée et la sortie des coupes et l'attente du laser
│   ├── crib.rs                                  la largeur de coupe et les feuilles, depuis les tables CSV du gestionnaire
│   ├── dxf_in.rs                                lit un dessin (DXF) : les cercles et les rectangles deviennent des ouvertures, le reste est une note
│   ├── dxf_out.rs                               écrit les ouvertures en dessin (DXF) de cercles et de rectangles
│   ├── eh3dfile.rs                              le projet .eh3d : les couches de pâte du travail entrent, les pochoirs vont dans leur branche
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── layer.rs                                 lit une couche depuis des octets et montre ce que dit le lecteur par son code
│   ├── layout.rs                                réduction par forme, vitres et panneau
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── openings.rs                              une partie de la logique
│   ├── output.rs                                une partie de la logique
│   ├── polygon.rs                               ouvertures qui suivent un polygone ou une piste en biais
│   ├── profile.rs                               une partie de la logique
│   ├── reasons.rs                               les motifs d'un refus dans la langue de la fenêtre
│   ├── server.rs                                le mode serveur : le résultat du programme conservé sur le serveur EH3D comme artefact
│   ├── sim.rs                                   un laser et une liaison simulés : lignes perdues, renvois, arrêt sûr et reprise
│   ├── unite.rs                                 réunit les formes d'un flash de macro en une pastille
│   └── window.rs                                l'état de la fenêtre sans écran : couche, matériau, paramètres, coupes, export et état
├── tests/
│   ├── fuzz.rs                                  tests à graine fixe : fichiers abîmés, coupures et nombres étranges
│   ├── dxf.rs                                   tests du dessin DXF, de la vitesse, de l'échelle du laser et des passes de la coupe
│   ├── estimate.rs                              tests du temps estimé d'un travail et de la vitesse rapide des réglages
│   ├── lead_forms.rs                            tests de l'entrée et de la sortie selon la forme de l'ouverture et de leurs réglages
│   ├── layout.rs                                réduction par forme, vitres, panneau, comparaison et aide
│   ├── panel_turn.rs                            cartes tournées d'un panneau, ponts des polygones et la disposition dans la fenêtre
│   ├── leads.rs                                 tests de l'entrée et de la sortie droites des coupes et du fichier de réglages
│   ├── reading.rs                               tests de lecture des fichiers : la limite de taille, le texte non UTF-8, les avis par code
│   ├── readme.rs                                tests qui exécutent ce que promettent le README et les scripts run
│   ├── stencil.rs                               tests de la bibliothèque et de la ligne de commande
│   ├── strict.rs                                tests de la ligne de commande : options et mots qu'elle ne connaît pas
│   ├── atomic_write.rs                          tests de l'écriture par un fichier temporaire renommé
│   ├── window_cli.rs                            tests qu'une compilation sans la fonctionnalité gui reste une ligne de commande
│   ├── window_config.rs                         tests qui comparent la fenêtre et la commande : réglages, ponts, dessin
│   ├── reqs.rs                                  tests du registre des exigences
│   ├── shape_open.rs                            tests des ouvertures depuis les pastilles macro, régions et pistes sur un axe
│   ├── ratio_limits.rs                          tests des limites de rapport, de leurs raisons et du code de sortie 1
│   ├── crib_kerf.rs                             tests de la largeur de coupe depuis le CSV, ses limites et les tables abîmées
│   ├── sheets.rs                                tests des feuilles du gestionnaire : lecteur, options, réglages et fenêtre
│   ├── dxf_out.rs                               tests du dessin des ouvertures : relecture, jamais sur un fichier existant
│   ├── project.rs                               tests du projet : branches, périmé, ligne de commande, fenêtre et feuilles
│   ├── unite.rs                                 tests des pastilles à plusieurs formes réunies
│   ├── cli.rs                                   tests de la ligne de commande : ce qui est refusé, ce qui est écrit et les codes de sortie
│   ├── generated_gcode.rs                       tests qui relisent le G-code écrit et le parcourent strictement
│   ├── more.rs                                  autres tests : les matériaux, la lecture d'une couche et les coupes
│   ├── placement.rs                             tests de `--origin` et `--bed` : où va le pochoir sur la feuille
│   ├── polygon.rs                               tests des ouvertures qui suivent un polygone ou une piste en biais
│   ├── private_corpus.rs                        tests des lecteurs sur une collection privée de fichiers d'exemple désignée par EH3D_CORPUS
│   ├── open_items.rs                            tests des sorties et valeurs refusées, des notes comptées, de la pâte oblongue et des pastilles peu ouvertes
│   ├── webs.rs                                  tests des ponts entre ouvertures, des ouvertures répétées, de la pâte contenue et de `check --json`
│   └── window_program.rs                        tests que la fenêtre écrit le même programme que `convert` avec les mêmes valeurs
├── examples/
│   ├── paste.gtp                                un exemple pour essayer le programme
│   ├── paste.dxf                                les mêmes pastilles en dessin (DXF)
│   └── stencil.cfg                              le fichier de réglages avec chaque valeur par défaut, comme l'imprime `eh3d-stencilcam config`
├── docs/
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   ├── THREAT_MODEL.md                          le modèle de menaces : ce qui est protégé, ce dont on se méfie
│   ├── leads-by-form.md                         entrée et sortie selon la forme, avec des valeurs calculées
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── structure.json                           données de l'image de Structure
│   └── THIRD_PARTY_NOTICES                      les mentions des tiers : les crates avec lesquelles le programme est construit et leurs licences
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre n'a pas encore été vue sur un écran et n'affiche pas les rapports de chaque ouverture : c'est le rôle de `check`.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Une pastille avec un trou n'est pas transformée en ouverture (une note dit pourquoi), un polygone est découpé avec des angles vifs (son pont avec les autres ouvertures est mesuré), les profils des matériaux sont des points de départ et il n'y a pas de découpe en plusieurs passes pour une feuille d'acier.

**Ensuite**

* L'essayer avec une vraie couche de pâte et un laser.
* Voir la fenêtre sur un écran et la compléter : une vue des rapports de pâte de chaque ouverture.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): les lecteurs de Gerber, Excellon et G-code
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): la gravure et la découpe laser
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): le visualiseur de couches Gerber
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): le magasin d'outils partagé par les programmes CAM
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): la vérification du G-code avant qu'il n'atteigne une machine

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Modèle de menaces](docs/THREAT_MODEL.md) : ce que le programme protège, ce dont il se méfie et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.
* [Mentions des tiers](docs/THIRD_PARTY_NOTICES) : les crates avec lesquelles le programme est construit, leurs licences et leurs mentions de droit d'auteur.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.

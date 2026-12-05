# Yasmani Menu

Le mod menu de **Projet Yasmani** pour GTA VI (version Xbox Series) : trainer, téléportation,
véhicules, armes, tenues, passage de cinématiques et de missions.

<p align="center">
  <img src="docs/menu-preview.png" alt="Aperçu du menu Yasmani" width="640">
</p>

`Yasmani.exe` injecte le menu dans le jeu en cours d'exécution, quelle que soit la version de
VIctory qui le lance (Yasmani, Darner, SandBar…). **Rien n'est modifié sur le disque** : ni les
fichiers du jeu, ni les sauvegardes.

## Utilisation

1. Lance le jeu comme d'habitude (ton lanceur, `Lancer-Yasmani.cmd`…).
2. Double-clique sur `Yasmani.exe`. Il trouve tout seul le jeu en cours et son fichier
   `game_scarlett_master.exe`. Tu peux aussi le lancer en premier : il attend le jeu.
3. Quand il affiche « Yasmani is in the game », ouvre le menu avec **F4**, ou **RB + flèche gauche**
   à la manette.

**Commandes du menu** : flèches / croix directionnelle (maintenir pour défiler), Entrée / A pour
choisir, Échap / B pour revenir, Page haut-bas / LB-RB pour changer de page.

**Raccourcis** : F5 véhicule, F6 armes, F7 retirer le niveau de recherche, F8 jamais recherché,
F9 mode dieu, F10 compagnon, F11 placer un accessoire.

## Contenu du menu

| Page | Ce qu'il y a |
|---|---|
| **Joueur** | santé, invincibilité, munitions, endurance, course rapide, proofs, pas de ragdoll, noclip |
| **Personnage** | jouer Jason / Lucia / Mandy, enregistrer la personne la plus proche et jouer son apparence, enlever / remettre des vêtements pièce par pièce |
| **Véhicule** | réparer, retourner, booster, invincible |
| **Armes** | n'importe quelle arme |
| **Monde** | téléportation au marqueur, heure, météo, ralenti, vider la zone, passer une mission ou une cinématique, sans PNJ |

## Mise à jour sans redémarrer le jeu

Menu → **Unload Yasmani** (dernier élément de la page principale), puis relance `Yasmani.exe`.
Le déchargement remet ce que le trainer avait changé (trafic, noclip, personnage).

## Compiler

Il faut Rust (toolchain MSVC) et Haxe 4 uniquement si tu changes l'apparence du menu.

```
cd src/mods/examples/trainer  &&  cargo +stable-x86_64-pc-windows-msvc build --release
cd src/mods/hotload           &&  cargo +stable-x86_64-pc-windows-msvc build --release
cd src/mods/examples/kbm      &&  cargo +stable-x86_64-pc-windows-msvc build --release
cd src
YASMANI_DEFAULT_MOD=.../yasmani_trainer.dll YASMANI_HOT_LOADER=.../yasmani_hotload.dll \
YASMANI_DEFAULT_CONFIG=.../yasmani.toml cargo +stable-x86_64-pc-windows-msvc build --release -p yasmani-patch -p yasmani-inject
```

Apparence du menu : `build.sh` dans `src/crates/yasmani/menu` (Haxe 4 + Python), puis recompiler le
trainer et `Yasmani.exe`. Le « Y » du logo est redessiné en vectoriel dans `Menu.hx` à partir des
traits du SVG officiel (`branding/yasmani-logo.svg` du dépôt Projet Yasmani) : le lecteur du jeu ne
décode pas les images bitmap embarquées, un logo en PNG faisait planter le menu.

## Journal

`yasmani.log` à côté du jeu : ce que le menu a fait, pour les rapports de bug.

## Crédits et licence

**Yasmani Menu** est une version renommée et restylée de [**Z-ROX**](../UPSTREAM-README.txt)
(mod menu et injecteur de trainer pour GTA VI sous VIctory), publié sous licence **GPL-3.0-or-later**.

- Les auteurs de Z-ROX ont écrit l'intégralité du runtime, de l'injecteur, du patcher, du trainer et
  des mods d'exemple. Seuls le nom, l'apparence du menu et le logo ont été changés ici.
- La licence complète est dans [`LICENSE`](LICENSE) (GPL-3.0). Si tu partages un `Yasmani.exe`
  modifié, partage aussi ses sources.

Le logo Projet Yasmani (Y au pinceau) est un dessin original, sans aucune image de Rockstar.
Les polices DejaVu Sans embarquées dans le menu sont sous leur propre licence
(`src/crates/yasmani/menu/DejaVu-LICENSE`).

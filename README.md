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
| **Joueur** | santé, invincibilité, munitions, endurance, course rapide, proofs, pas de ragdoll, noclip, vraie vue à la première personne |
| **Personnage** | jouer Jason / Lucia / Mandy, enregistrer la personne la plus proche et jouer son apparence, enlever / remettre des vêtements pièce par pièce |
| **Véhicule** | réparer, retourner, booster, invincible, **nitro** (rechargée en permanence), **préréglages d'usine** (police, taxi, couleurs, pièces) |
| **Armes** | n'importe quelle arme |
| **Monde** | téléportation au marqueur, heure, météo, ralenti, vider la zone, passer une mission ou une cinématique, sans PNJ |
| **Armes spéciales** | balles explosives, incendiaires, pistolet de téléportation, de suppression, à force ; télékinésie |
| **Éditeur d'objets** | placer un objet (modèles chargés autour de toi, ou par hash), le déplacer et le tourner sur 6 axes, le figer, le supprimer, liste des objets placés |
| **Argent** | soldes portefeuille, banque, planque et total, lus par les fonctions du jeu (lecture seule) |

**Télékinésie** : vise une voiture, une personne ou un objet, appuie sur **E** (croix droite à la manette)
pour la saisir ; elle suit ta visée ; **tire** pour la lancer, relâche la visée pour la lâcher.

**Éditeur d'objets au clavier** (« Contrôle clavier » activé, menu fermé) : pavé numérique **4/6** X,
**8/2** Y, **9/3** Z ; **Ctrl** + ces touches pour tourner (8/2 tangage, 9/3 roulis, 4/6 lacet) ;
**Maj** plus vite ; **5** objet suivant. À la manette : page « Objet sélectionné », une ligne par axe.

Si le jeu n'a pas une des commandes utilisées, la ligne dit « indisponible » et rien n'est appelé.
Les néons ne sont pas proposés : aucune commande ni adresse connue ne les pilote dans cette version.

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

### Sources des fonctions ajoutées

Hashes, arguments et adresses vérifiés dans l'exécutable de la version 0x6AF783D4 (désassemblage des
handlers) ; idées et données reprises de projets libres compatibles avec la GPL-3.0 :

| Source | Licence | Repris |
|---|---|---|
| [modpapi/scripthook-vi](https://github.com/modpapi/scripthook-vi), © 2026 the ScriptHook VI contributors | GPL-3.0 | base de natives de la version 1794606036 (hashes et cellules : `SET_PED_CAN_RAGDOLL`, `IS_PED_SHOOTING`, gel, collision, rotation, préréglages) ; noms des préréglages véhicule (`vehicle_presets.tsv` → `preset_names.rs`) ; le piège du `SET_ENTITY_COORDS` répété (`docs/TRAINER.md`) |
| [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene), © 2026 ACDevkit and the Kerosene contributors | MIT | boucle des armes spéciales (`src/weapons.cpp`), lecture/application des préréglages (`src/vehpresets.cpp`), trace des natives d'items véhicule (ajout `0xF8D9…` / retrait `0xBAF4…`), getters de soldes (`src/wallet.cpp`) |
| [letilav0/VISE](https://github.com/letilav0/VISE), © 2026 letilav0 | MIT | natives nitro (capacité / niveau), principe de la télékinésie, vue 1re personne |
| [KillianG/gta6-mod-sdk](https://github.com/KillianG/gta6-mod-sdk), © 2026 KillianG | MIT | adresses des getters de soldes (`src/game/wallet.cpp`) |
| [x225franc/Z-ROX-Mod-Menu](https://github.com/x225franc/Z-ROX-Mod-Menu) | GPL-3.0 | vue 1re personne par `0xF800DCFF50A3EC2B` |

Les avis de licence MIT complets sont dans [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).
Rien n'est repris de Menyoo.

Le logo Projet Yasmani (Y au pinceau) est un dessin original, sans aucune image de Rockstar.
Les polices DejaVu Sans embarquées dans le menu sont sous leur propre licence
(`src/crates/yasmani/menu/DejaVu-LICENSE`).

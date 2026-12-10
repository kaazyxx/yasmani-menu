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
choisir, Échap / B pour revenir, Page haut-bas / LB-RB pour changer de page, **gauche / droite**
pour changer une valeur (« 5 »), **Tab / Y** pour épingler une ligne dans les Favoris.

**Raccourcis** : F5 véhicule, F6 armes, F7 retirer le niveau de recherche, F8 jamais recherché,
F9 mode dieu, F10 compagnon, F11 placer un accessoire ; dix raccourcis de plus réglables dans
Paramètres › Raccourcis personnalisés (no-clip, invincibilité, TP au repère, réparer, nettoyer,
effacer la recherche, super saut, télékinésie, dernier véhicule, chute).

## Contenu du menu

La page principale reprend les sections de Menyoo DX12 (libellés de ses packs de langue, MIT) ;
le détail option par option, avec ce qui est impossible et pourquoi, est dans `MENYOO-PARITY.md`
(dossier Gta6).

| Page | Ce qu'il y a |
|---|---|
| **Favoris / Recherche globale** | les lignes épinglées ; une recherche dans tout le menu |
| **Options du joueur** | santé, invincibilité, munitions, endurance, course, immunités (toutes), recherche et police, super saut / course, champ de force, no-clip, télékinésie, invisibilité, opacité, gel, sans gravité / collision, souffle infini, capacité spéciale, vue 1re personne, actions (nettoyer, mains en l'air, couvert...) |
| **Apparence, garde-robe** | Jason / Lucia / Mandy, jouer n'importe quel PNJ (863 modèles nommés) ou animal, devenir le PNJ proche, prendre sa tenue, tenues sauvegardées, vêtements pièce par pièce |
| **Options de véhicules** | réparer, laver, réparation auto, indestructible, pneus, nitro, préréglages d'usine (ou aléatoire), portières, phares, serrures, cascades, pilote automatique, burnout, boost klaxon, limites de vitesse, gravité, invisibilité |
| **Générateur de véhicules** | tous les véhicules ; dedans ou non, invincible, supprimer le précédent, dernier, aléatoire, par hash |
| **Options d'armes** | toute arme, kits du jeu, munitions, armes spéciales (16 modes : explosives, incendiaires, téléportation, suppression, force, foudre, feu d'artifice, eau, gel, soin, lanceur / vol de véhicule, frappe aérienne, échange d'âmes, un coup, explosion au choix) |
| **Téléportation** | repère, coordonnées, pas, lieux sauvegardés, chutes libres, second personnage |
| **Météo / Heure** | types, pluie, neige, éclairs, cycle ; heure, pause, synchro PC, vitesse du jour et du jeu, ralenti en visant, monde figé |
| **Monde et population** | missions et cinématiques, sans PNJ, densités, police / trains / bateaux, fuite, émeute, météores, explosions, actions sur les PNJ et véhicules proches |
| **PNJ, escouade et IA** | gardes du corps en escouade, tueurs à gages, clones, ordres, générateur de PNJ |
| **Éditeur d'objets** | placer, déplacer et tourner sur 6 axes, figer, supprimer |
| **Argent et banque** | soldes (lecture), ajouter de l'argent liquide |
| **Options diverses / Paramètres** | caméra libre, secousses, filtres d'écran, HUD (coordonnées, vitesse, horloge, FPS, boussole), radio, inspecteur ; sons du menu, raccourcis, remise à zéro |

**Télékinésie** : vise une voiture, une personne ou un objet, appuie sur **E** (croix droite à la manette)
pour la saisir ; elle suit ta visée ; **tire** pour la lancer, relâche la visée pour la lâcher.

**Éditeur d'objets au clavier** (« Contrôle clavier » activé, menu fermé) : pavé numérique **4/6** X,
**8/2** Y, **9/3** Z ; **Ctrl** + ces touches pour tourner (8/2 tangage, 9/3 roulis, 4/6 lacet) ;
**Maj** plus vite ; **5** objet suivant. À la manette : page « Objet sélectionné », une ligne par axe.

Si le jeu n'a pas une des commandes utilisées, la ligne dit « indisponible » et rien n'est appelé.
Deuxième passe (10/12/2026) : les 2 063 options de Menyoo ont été revues une par une (`docs/parity/audit.tsv`,
`MENYOO-PARITY.md`). Ajouts : niveau de la mer, gravité du monde, échelle du joueur, 1 414 lieux nommés,
garde-robe pièce par pièce (vêtements, coiffures, maquillage, tatouages, variantes), corps (36 zones), démarches,
cris, salle de sport, atelier (catégories et pièces du véhicule, peintures du jeu, néons proposés en articles,
plaque, extras, fumée des pneus, traceurs), carburant, catégories de véhicules, véhicules sauvegardés,
1 424 animations, attaches et scènes de l'éditeur, zombies et vagues, usure et armes spéciales en plus,
thèmes / position / taille du menu et HUD (réticule, bandes, télémétrie, horloge), travelling, chaos et
arc-en-ciel, presse-papiers, portails, scripts. Ce qui reste impossible (multijoueur, outils internes de
Menyoo, néon et peinture en RVB libre, réglages de la vue 1re personne...) est listé avec son blocage exact.

## Mise à jour sans redémarrer le jeu

Menu → **Unload Yasmani** (dernier élément de la page principale), puis relance `Yasmani.exe`.
Le déchargement remet ce que le trainer avait changé (trafic, noclip, personnage).

## Affichage DirectX 12

`yasmani_overlay.dll` (à côté de `Yasmani.exe`) dessine le menu par-dessus le jeu en DirectX 12, dans une mise en page proche de Menyoo, avec [hudhook](https://github.com/veeenu/hudhook) (MIT). Sans ce fichier, le menu utilise l'affichage du jeu.

## Compiler

Il faut Rust (toolchain MSVC) et Haxe 4 uniquement si tu changes le film du menu (`Menu.hx` ; les thèmes, la position et la taille se règlent sans recompiler, dans Paramètres › Thème du menu).

```
cd src/mods/overlay           &&  cargo +stable-x86_64-pc-windows-msvc build --release   # yasmani_overlay.dll, à côté de Yasmani.exe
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
| modpapi/scripthook-vi (suite) | GPL-3.0 | ~120 natives de `more.rs` avec leurs cellules et le comportement vu en jeu (`samples/trainer/trainer.hpp`, `docs/TRAINER.md`) ; noms des 863 modèles de personnes et des 217 kits d'armes (`ped_models.tsv`, `loadouts.tsv` → `ped_names.rs`) |
| [x225franc/Z-ROX-Mod-Menu](https://github.com/x225franc/Z-ROX-Mod-Menu) | GPL-3.0 | vue 1re personne par `0xF800DCFF50A3EC2B` |
| chiev-vi (GPL-3.0, sur ScriptHook VI) | GPL-3.0 | adresses des fonctions du jeu de `raw.rs` (niveau de la mer, échelle, LOD, tenues, articles MetaPed, listes de pièces de véhicule, composant moteur, repère, sol, stats, mode vitesse max), elles-mêmes reprises de Menyoo DX12 v3.1.0 (MIT) ; résultats de ses tests en jeu ; couleur du ciel |
| ACDevkit/Kerosene (suite) | MIT | ids et catégories du catalogue de vêtements (sans noms), 1 424 scénarios d'animation, catégories des véhicules, méthode des contrôles du corps (Modmee, GPL-3.0 ; recherche de **KLVS et Z-ROX**) |
| [gtadb.org](https://map.gtadb.org) « GTA VI Landmarks Data » via Kerosene | CC BY 4.0 | positions des 1 414 lieux nommés (`places.rs`) |
| letilav0/VISE (suite) | MIT | plaque d'immatriculation (données de plaque), carburant, traceurs, style de démarche |

Les avis de licence MIT complets sont dans [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).
De Menyoo DX12 ne sont repris que les libellés et leur traduction française (packs de langue `config/languages`, © joeplenty, licence MIT) ; aucun code ni fichier binaire.

Le logo Projet Yasmani (Y au pinceau) est un dessin original, sans aucune image de Rockstar.
Les polices DejaVu Sans embarquées dans le menu sont sous leur propre licence
(`src/crates/yasmani/menu/DejaVu-LICENSE`).

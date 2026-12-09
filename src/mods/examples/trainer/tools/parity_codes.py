"""Feature codes for parity.py: code -> (status, section (empty: keep), where in Yasmani, mechanism, source)."""
A1 = 'ajouté (passe 1)'
A2 = 'ajouté (passe 2)'
D = 'déjà là'
CH = 'chiev-vi (GPL-3.0) / Menyoo DX12 v3.1.0 (MIT), relu par désassemblage'
SH = 'scripthook-vi (GPL-3.0)'
KE = 'Kerosene (MIT)'
YA = 'Yasmani / Z-ROX (GPL-3.0)'
GT = 'gtadb.org (CC BY 4.0) via Kerosene (MIT)'
OWN = 'code Yasmani (passe 2)'
CODES = {
    # ---- batch 1: world, superpowers, places, vehicle engine
    'sea': (A2, 'Monde › Eau', 'Monde › Eau et niveau de la mer (curseur -50..+120 m, préréglages +3/+8/+25/+60/-50, retour à 0)', 'raw::sea_level : gestionnaire d’eau [0x092DB3B0], quads +0x18, grille 60×68 (+0x138), rechargement +0xC150 ; vérif. code 0x04E600E6', CH),
    'waves': (A2, 'Monde › Eau', 'Monde › Eau › État de la mer (0 calme … 5 agitée … 8 tempête … 12 ouragan)', 'WATER_OVERRIDE_SET_STRENGTH 0x4D39395F74FBE457 (handler 0x03E91F70 : 1 f32)', SH),
    'grav': (A2, 'Monde › Gravité', 'Monde › Gravité du monde (échelle 0..3, Zéro-G, Lune, Faible, Terre, Lourde, Super-glu, rafale lunaire)', 'raw::world_gravity → 0x01CA5040 (écrit l’échelle 0x06C31090, gravité moteur de chaque véhicule = échelle × 9,8) ; joueur : intégration Yasmani image par image', CH + ' + désassemblage'),
    'pgrav': (A2, 'Monde › Gravité', 'Monde › Gravité › Gravité du monde sur le joueur', 'position du moteur image par image (chute ralentie, saut renforcé)', OWN),
    'zerog': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Flottement zéro-G', 'SET_PED_GRAVITY 0x495269F5600BB849 + position image par image', SH),
    'antigrav': (A1, 'Monde › Gravité', 'Monde et population › Trafic anti-gravité', 'SET_VEHICLE_GRAVITY 0x588ADBCC60B33179', SH),
    'tk': (D, '', 'Options d’armes › Armes spéciales › Télékinésie (viser, E pour saisir, tirer pour lancer)', 'SET_ENTITY_COLLISION + position du moteur', 'VISE (MIT) / Yasmani'),
    'vehgrav': (A2, 'Véhicule', 'Options de véhicules › Gravité du véhicule (0..35 m/s² ; 35 = adhérence maximale) / remettre', 'raw::vehicle_engine → composant moteur 0x04DB7A10, gravité 0x011D9480', CH),
    'siren': (A2, 'Véhicule › Phares', 'Options de véhicules › Sirène', 'raw::vehicle_engine → 0x00B40850 (bit 0 de +0x220)', CH),
    'lightmult': (A2, 'Véhicule › Phares', 'Options de véhicules › Puissance des phares (0,5..10)', 'raw::vehicle_engine → 0x03D52950', CH),
    'scale': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs et échelle › Échelle du joueur (0,2..3)', 'raw::set_entity_scale : matrice normalisée × échelle via SetMatrix (vtable +0x170), tenue image par image', CH),
    'burst': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Rafale minuscule / géant', 'raw::set_entity_scale 0,4 ↔ 2,0 pendant 4 s', CH),
    'btscale': (A2, 'Heure', 'Options d’heure › Vitesse du ralenti en visant (0,15..0,75)', 'set_slow_motion (SET_TIME_SCALE)', YA),
    'bird': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Vol d’oiseau (maintenir Saut)', 'position du moteur image par image', OWN),
    'grapple': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Grappin / toile (viser + maintenir G)', 'rayon depuis la caméra + position image par image', OWN),
    'superpunch': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Super coup de poing', 'INPUT_ATTACK + APPLY_FORCE (impulsion) sur la personne devant', OWN),
    'drunk': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Mode ivre', 'modificateur timecycle + secousse caméra + titubation (position)', OWN),
    'drunkwarp': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Saut d’ivrogne', 'téléportation aléatoire 2..6 m', OWN),
    'wobble': (A2, 'Joueur › Super-pouvoirs', 'Joueur › Super-pouvoirs › Vision vacillante (10 s)', 'secousse caméra + modificateur timecycle', OWN),
    'lod': (A2, 'Divers › Visuels', 'Options diverses › Visuels › Distance d’affichage (1,00..2,50)', 'raw::lod_scale → 0x03E57BB0 (forçage par image)', CH),
    'lodlow': ('impossible : une échelle LOD sous 1,0 a fait planter le rendu du jeu dans le test de chiev-vi du 06/12 (budget de streaming abaissé) ; Yasmani ne propose que 1,00..2,50', 'Divers › Visuels', '—', '0x03E57BB0', CH),
    'peak': (A2, 'Téléportation et repères', 'Téléportation › Saut du sommet (900 m)', 'CEntity::SetPosition', YA),
    'places': (A2, 'Téléportation › Lieux', 'Téléportation › Lieux (1 414 lieux nommés par région et catégorie, recherche) ; ce nom précis est un lieu inventé par Menyoo, son équivalent réel est dans la liste', 'données gtadb.org (CC BY 4.0) via Kerosene data/locations.txt → places.rs ; sol trouvé à l’arrivée', GT),
    'placewp': (A2, 'Téléportation › Lieux', 'Téléportation › Lieux : poser un repère au lieu d’y aller', 'setter du repère 0x02761060 (raw::set_waypoint) ou Game::set_waypoint', CH),
    'gamespeed': (A1, 'Heure', 'Options d’heure › Vitesse du jeu', 'SET_TIME_SCALE 0xAF7AB7A9697D509F', SH),
    'turbo': (A2, 'Heure', 'Options d’heure › Vitesse du jeu (jusqu’à 3,00 ; au-dessus de 1 le mode « max » est activé)', 'SET_TIME_SCALE + mode max (u32 0x0AB778B0, vérif. 0x03E957CA)', CH),
}
KM = 'Kerosene (MIT) : catalogue d’articles (ids seulement) et catégories MetaPed'
CODES.update({
    # ---- batch 2: appearance
    'ward': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe pièce par pièce (catégories → articles, variantes gauche/droite, Entrée : porter ; recherche)', 'raw::catalogue (table swiss [0x0AB566C0] + type × 0x30) ; raw::equip_item : recherche 0x00065FB0, variantes 0x03E47940, poignée 0x01A67930, streaming 0x019E4DD0 / 0x007A0E80, pose 0x019E4E60', CH + ' ; ' + KM),
    'wardslot': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › (catégorie) › Retirer cette catégorie / Pièces portées', 'raw::remove_categories → 0x027AB720 (raison 0x1D)', CH),
    'tattoo': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Tatouages (empilés, variantes) — la catégorie apparaît si le catalogue du jeu contient les ids de tatouage de Kerosene ; sinon sous « Moteur : … »', 'raw::equip_item (empiler) ; catégories : catalogue Kerosene', CH + ' ; ' + KM),
    'tatrm': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Retirer tous les tatouages', 'raw::remove_categories (raison 1) sur les catégories MetaPed des articles « Tatouages »', CH + ' ; ' + KM),
    'textures': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Textures : variante suivante / au hasard de chaque pièce portée', 'raw::worn_items + raw::item_variations (+0x0C / +0x10, pas 0xB8) + raw::equip_item', CH + ' + désassemblage'),
    'modeloutfits': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Tenues du modèle (liste par tirages du jeu) / Tenue aléatoire du modèle', 'raw::model_outfits / apply_outfit : 0x0075F0E0 (tirage), 0x0075E940 (recherche), 0x02797AE0 (pose)', CH),
    'outfithash': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Tenue par hash', 'raw::apply_outfit → 0x0075E940 + 0x02797AE0', CH),
    'warcopy': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Pièces du PNJ le plus proche / Copier toutes ses pièces', 'raw::worn_items (MetaPed +0x160 / +0x168) + raw::equip_item', CH),
    'worn': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Pièces portées (inspecter, retirer)', 'raw::worn_items', CH),
    'partset': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Sauvegarder les pièces portées / Jeux de pièces sauvegardés (le corps se règle dans Corps et morphologie)', 'Store Yasmani (parts.*) + raw::equip_item', OWN),
    'strip': (A2, 'Apparence › Garde-robe', 'Apparence › Garde-robe › Tout enlever / Rester déshabillé (sous-vêtements gardés)', 'raw::strip : catégories portées non « corps » (0x011D6060) retirées par 0x027AB720', CH),
    'stripauto': (A2, 'Apparence et garde-robe', 'Apparence › Déshabiller les PNJ (continu)', 'raw::strip toutes les 2 s sur les personnes à 15 m', CH),
    'npcoutfits': (A2, 'Apparence et garde-robe', 'Apparence › Tenues aléatoires des PNJ proches', 'raw::apply_outfit(0) sur chaque personne à 30 m', CH),
    'lockskin': (A2, 'Apparence et garde-robe', 'Apparence › Garder ce personnage en permanence', 'Game::set_player_model à nouveau dès que le jeu remet un autre modèle (toutes les 2 s)', OWN),
    'body': (A2, 'Apparence › Corps', 'Apparence › Corps et morphologie (graisse, muscle, 36 zones -1..+1, Jason / Lucia)', 'raw::body_store / body_set : magasin de paramètres (0x04D9FA40, types 0x0ABC3B18 / 0x099A9FE8 / 0x0A95DF30), setter 0x04F95310', 'Kerosene bodyshape.cpp (MIT), méthode Modmee (GPL-3.0) sur la recherche de KLVS et Z-ROX'),
    'bodypreset': (A2, 'Apparence › Corps', 'Apparence › Corps et morphologie › Préréglages (athlétique, bodybuilder, costaud, sec, mince, haltérophile)', 'raw::body_set (graisse / muscle / taille)', 'Kerosene (MIT) / KLVS et Z-ROX'),
    'bodysize': (A2, 'Apparence › Corps', 'Apparence › Corps et morphologie › Taille du corps (1,00..1,25, jamais plus petit)', 'raw::body_size : w des lignes 1-2 des matrices du ped (+0x1C / +0x2C)', 'Kerosene (MIT)'),
    'bodyreset': (A2, 'Apparence › Corps', 'Apparence › Corps et morphologie › Tout remettre à zéro', 'valeurs d’origine relues puis réécrites', 'Kerosene (MIT)'),
    'bodyhold': (A2, 'Apparence › Corps', 'Apparence › Corps et morphologie › Maintenir le corps', 'réécriture toutes les 500 ms', 'Kerosene (MIT)'),
    'gym': (A2, 'Apparence › Corps', 'Apparence › Salle de sport et forme (poids, muscle, cardio, concentration 1..5, lire, tout à 5)', 'raw::stat_get / stat_set : stat 0x29BF0DEE × pistes, portée charjason / charlucia ; validité 0x012D0610, lecture 0x00CA3610, écriture 0x0332F990, garde 0x085687C0', 'chiev-vi (GPL-3.0), ids de Menyoo DX12 v3.1.0 rvas.json (MIT)'),
    'gymweight': (A2, 'Apparence › Corps', 'Apparence › Salle de sport › Niveau de poids (écrit ; chiev-vi n’a vu aucun changement visible du poids au test du 06/12)', 'raw::stat_set (piste 0x9C0E774C)', 'chiev-vi (GPL-3.0)'),
    'gymread': (A2, 'Apparence › Corps', 'Apparence › Salle de sport › Lire les niveaux actuels', 'raw::stat_get', 'chiev-vi (GPL-3.0)'),
    'walk': (A2, 'Apparence › Démarche', 'Apparence › Démarches (analyser les démarches autour, copier celle du PNJ le plus proche, au hasard, par défaut, liste ; numérotées : le jeu n’a pas de noms lisibles)', '_SET_PED_WALK_STYLE 0x8FF7D24E3A0C8899 (handler 0x04BDAA60 → 0x04BDFEB0), lecture : composant 0x04DD79F0 +0x1610 ; défaut 0xBA5FD42BD0178906', 'VISE (MIT) + désassemblage'),
    'voice': (A2, 'Apparence › Voix', 'Apparence › Voix et cris › Type de cri (0..20) / Crier maintenant', 'PLAY_PAIN 0xFC75A31343651E99 (handler 0x04BF2E40 : ped, i32, f32, bool)', SH + ' + désassemblage'),
    'voicerand': (A2, 'Apparence › Voix', 'Apparence › Voix et cris › Cri au hasard / Cris automatiques', 'PLAY_PAIN', SH),
    'animalwarn': (A2, 'Apparence › Voix', 'Apparence › Voix et cris › Grogner / rugir (animal)', 'TASK_COMBAT_ANIMAL_WARN 0x8499F169069F0C2A', SH),
    'animalattack': (A2, 'Apparence et garde-robe', 'Apparence › Voix et cris › Attaque d’animal sur la touche d’attaque', 'TASK_COMBAT_ANIMAL_CHARGE_PED 0x30660C9711C55BEB', SH),
    'speech': ('impossible : les répliques nommées (saluer, insulter, merci…) passent par PLAY_PED_AMBIENT_SPEECH_NATIVE (0xD72BDB9D71FB0122, handler 0x04BF3050) qui n’accepte qu’un pointeur de paramètres situé dans les fenêtres mémoire du script ([0x0ABCE178], [0x0ABCE1E8]) : un pointeur venant d’un mod est refusé ; les cris (PLAY_PAIN) sont proposés à la place', 'Apparence › Voix', '—', '0xD72BDB9D71FB0122', SH),
    'bags': ('impossible : un sac posé par le chemin MetaPed a fait disparaître le personnage au test de chiev-vi (06/12) ; les sacs fonctionnels (rangement) sont des objets d’inventaire que seuls les scripts du jeu créent (VI_GIVE_ITEM_TO_PED_ASYNC refusé depuis un mod dans les tests de chiev-vi / Kerosene) — catégorie Sacs bloquée dans la garde-robe', 'Apparence › Sacs', '—', '0x019E4E60 / 0xF6B90B9A3B4F8493', 'chiev-vi (GPL-3.0), Kerosene (MIT)'),
    'animalfur': ('impossible : les animaux n’ont pas de données MetaPed (0x00FE83B0 renvoie 0), le chemin des tenues/variantes ne les atteint pas ; leur échelle est réglable (Super-pouvoirs)', 'Apparence › Garde-robe', '—', '0x00FE83B0', CH),
    'mp': ('impossible : multijoueur / salons / relais propres à Menyoo (son relais privé), hors d’un trainer solo', 'Online (P2P Co-Op)', '—', '—', '—'),
    'skins': (A1, 'Apparence et garde-robe', 'Apparence › Jouer n’importe quel PNJ / animal, Jason / Lucia / Mandy, devenir le PNJ proche', 'Game::set_player_model + noms scripthook-vi', SH),
    'takeoutfit': (A1, 'Apparence et garde-robe', 'Apparence › Prendre la tenue du PNJ (1 clic)', 'appearance::Outfit', YA),
    'stripnearby': (A1, 'Apparence et garde-robe', 'Apparence › Déshabiller les PNJ proches', 'appearance::Outfit, Ped::take_off', YA),
    'savedoutfits': (A1, 'Apparence et garde-robe', 'Apparence › Tenues sauvegardées / Sauvegarder la tenue actuelle', 'appearance::Outfit + Store', YA),
    'charclothes': (A1, 'Apparence et garde-robe', 'Apparence › Personnage › vêtements (mettre / enlever, tout enlever, remettre)', 'appearance::Outfit, Ped::take_off', YA),
    'restoremodel': (A1, 'Apparence et garde-robe', 'Apparence › Restaurer le personnage d’origine', 'Game::restore_player_model', YA),
    'randomskin': (A1, 'Apparence et garde-robe', 'Apparence › Personnage aléatoire', 'Game::set_player_model', YA),
})

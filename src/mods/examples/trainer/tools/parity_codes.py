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

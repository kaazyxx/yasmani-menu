"""Writes src/lsc_names.rs: French names for vehicle mod slots. A slot (mod category) is the joaat
hash of its plain name (checked: engine 0x1324C9DA, brakes 0x3A25339A, suspension 0xE6DE018F, spoiler
0x8CB81681, transmission 0x03BC4FB4, exhaust 0x80116E55, tracker 0x8C570222, paint1_colour 0xFDB508CB
match the values chiev-vi / Kerosene / VISE read in the game). Slots not in this list show their hash."""
import sys

def joaat(s):
    h = 0
    for c in s.lower().encode():
        h = (h + c) & 0xFFFFFFFF; h = (h + (h << 10)) & 0xFFFFFFFF; h ^= h >> 6
    h = (h + (h << 3)) & 0xFFFFFFFF; h ^= h >> 11; h = (h + (h << 15)) & 0xFFFFFFFF
    return h

N = {
    'engine': 'Moteur', 'brakes': 'Freins', 'transmission': 'Boîte de vitesses', 'gearbox': 'Boîte de vitesses',
    'suspension': 'Suspension', 'spoiler': 'Aileron', 'exhaust': 'Échappement', 'livery': 'Livrée', 'wheels': 'Roues',
    'wheel': 'Roues', 'front_wheels': 'Roues avant', 'rear_wheels': 'Roues arrière', 'tyres': 'Pneus', 'tires': 'Pneus',
    'tyre_smoke': 'Fumée des pneus', 'tire_smoke': 'Fumée des pneus', 'tint': 'Teinte des vitres', 'window_tint': 'Teinte des vitres',
    'windows': 'Vitres', 'plate': 'Plaque', 'plates': 'Plaque', 'plate_style': 'Style de plaque', 'plate_holder': 'Support de plaque',
    'vanity_plate': 'Plaque fantaisie', 'neon': 'Néons', 'neons': 'Néons', 'underglow': 'Néons (dessous)', 'neon_colour': 'Couleur des néons',
    'paint1_colour': 'Peinture principale', 'paint2_colour': 'Peinture secondaire', 'paint3_colour': 'Peinture nacrée / accent',
    'paint4_colour': 'Peinture 4', 'paint1': 'Peinture principale', 'paint2': 'Peinture secondaire', 'paint': 'Peinture',
    'pearlescent': 'Nacré', 'wheel_colour': 'Couleur des jantes', 'interior_colour': 'Couleur intérieure', 'dashboard_colour': 'Couleur du tableau de bord',
    'boost': 'Nitro', 'nitrous': 'Nitro', 'turbo': 'Turbo', 'tracker': 'Traceur', 'integrated_tracker': 'Traceur intégré',
    'advanced_tracker': 'Traceur avancé', 'alarm': 'Alarme', 'armour': 'Blindage', 'armor': 'Blindage', 'horn': 'Klaxon',
    'front_bumper': 'Pare-chocs avant', 'rear_bumper': 'Pare-chocs arrière', 'bumper_front': 'Pare-chocs avant', 'bumper_rear': 'Pare-chocs arrière',
    'skirts': 'Bas de caisse', 'side_skirts': 'Bas de caisse', 'grille': 'Calandre', 'bonnet': 'Capot', 'hood': 'Capot', 'roof': 'Toit',
    'fender': 'Ailes', 'fenders': 'Ailes', 'left_fender': 'Aile gauche', 'right_fender': 'Aile droite', 'chassis': 'Châssis',
    'rollcage': 'Arceau', 'roll_cage': 'Arceau', 'xenon': 'Phares xénon', 'headlights': 'Phares', 'lights': 'Feux', 'taillights': 'Feux arrière',
    'interior': 'Intérieur', 'seats': 'Sièges', 'steering': 'Volant', 'steering_wheel': 'Volant', 'dashboard': 'Tableau de bord', 'dial': 'Compteurs',
    'speakers': 'Haut-parleurs', 'door_speakers': 'Haut-parleurs de portière', 'trunk': 'Coffre', 'hydraulics': 'Hydrauliques',
    'engine_block': 'Bloc moteur', 'air_filter': 'Filtre à air', 'struts': 'Barres anti-rapprochement', 'arch_cover': 'Passages de roue',
    'aerials': 'Antennes', 'antenna': 'Antenne', 'trim': 'Garnitures', 'tank': 'Réservoir', 'mirrors': 'Rétroviseurs', 'wing': 'Aileron',
    'splitter': 'Lame avant', 'diffuser': 'Diffuseur', 'wrap': 'Covering', 'wraps': 'Coverings', 'decal': 'Stickers', 'decals': 'Stickers',
    'stickers': 'Stickers', 'stripes': 'Bandes', 'dirt': 'Saleté', 'wear': 'Usure', 'truckbed': 'Benne', 'cargo': 'Chargement',
    'propset_exterior': 'Accessoires extérieurs', 'propset_interior': 'Accessoires intérieurs', 'snorkel': 'Snorkel', 'roof_rack': 'Galerie',
    'bullbar': 'Pare-buffle', 'lightbar': 'Rampe de phares', 'winch': 'Treuil', 'ladder': 'Échelle', 'subwoofer': 'Caisson de basses',
    'stereo': 'Autoradio', 'radio': 'Autoradio', 'keys': 'Clés', 'immobiliser': 'Antidémarrage', 'immobilizer': 'Antidémarrage',
    'fire_retardant': 'Ignifuge', 'bulletproof_tyres': 'Pneus pare-balles', 'tyre_type': 'Type de pneus', 'rims': 'Jantes',
    'front_wheel': 'Roue avant', 'rear_wheel': 'Roue arrière', 'body_kit': 'Kit carrosserie', 'bodykit': 'Kit carrosserie', 'widebody': 'Kit large',
    'seat': 'Siège', 'shifter': 'Levier de vitesses', 'pedals': 'Pédalier', 'gauges': 'Compteurs', 'roof_scoop': 'Écope de toit',
    'hood_scoop': 'Écope de capot', 'vents': 'Ouïes', 'sideboards': 'Marchepieds', 'bed_cover': 'Couvre-benne', 'tailgate': 'Hayon',
    'canopy': 'Hard-top', 'frame': 'Cadre', 'forks': 'Fourche', 'handlebars': 'Guidon', 'fuel_tank': 'Réservoir', 'fairing': 'Carénage',
    'windscreen': 'Pare-brise', 'windshield': 'Pare-brise', 'sissy_bar': 'Sissy bar', 'saddlebags': 'Sacoches', 'mudguard': 'Garde-boue',
    'front_mudguard': 'Garde-boue avant', 'rear_mudguard': 'Garde-boue arrière', 'tow_hitch': 'Attelage', 'spare_wheel': 'Roue de secours',
}

def main(out):
    seen = {}
    for k, v in N.items():
        seen.setdefault(joaat(k), (v, k))
    with open(out, 'w', encoding='utf-8', newline='\n') as o:
        o.write('//! Vehicle mod slot names. GENERATED by tools/gen_lsc_names.py: do not edit.\n\n')
        o.write('/// (joaat of the slot name, French name), sorted by hash\n')
        o.write('pub const SLOTS: &[(u32, &str)] = &[\n')
        for h in sorted(seen):
            o.write('    (0x%08X, "%s"), // %s\n' % (h, seen[h][0], seen[h][1]))
        o.write('];\n')
    print(len(seen), 'slot names')

main(sys.argv[1])

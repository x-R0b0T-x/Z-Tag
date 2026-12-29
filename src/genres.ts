// Complete Discogs primary genres (15), prioritized everyday catalog (~85 popular genres),
// and comprehensive worldwide style catalog (~750+ deduplicated styles & nuances).

export const PRIMARY_DISCOGS_GENRES: string[] = [
  'Electronic',
  'Rock',
  'Pop',
  'Hip-Hop',
  'Jazz',
  'Funk / Soul',
  'Classical',
  'Reggae',
  'Blues',
  'Latin',
  'Folk, World, & Country',
  'Stage & Screen',
  'Brass & Military',
  "Children's",
  'Non-Music',
];

// High-priority everyday genres surfaced first when typing a letter (e.g. "D" -> Dance,
// Deep House, Disco, Drill, Drum & Bass, Dub, Dubstep...) or when opening an empty Genre field.
export const POPULAR_GENRES: string[] = [
  // A
  'Acoustic', 'Afrobeats', 'Alternative Rock', 'Amapiano', 'Ambient', 'Anime', 'Arabic Pop',
  // B
  'Bachata', 'Ballad', 'Bass House', 'Blues', 'Bollywood', 'Bossa Nova', 'Breakbeat',
  // C
  'Celtic', 'Chanson Française', 'Chillout', 'Classical', 'Club', 'Country', 'Cumbia',
  // D
  'Dance', 'Dance-Pop', 'Dancehall', 'Deep House', 'Disco', 'Downtempo', 'Drill',
  'Drum & Bass', 'Dub', 'Dubstep',
  // E
  'Electro', 'Electro House', 'Electronic', 'Eurodance', 'Eurobeat',
  // F
  'Folk', 'French Touch', 'Frenchcore', 'Funk', 'Future House',
  // G
  'Gabber', 'Gospel', 'Grime', 'Grunge',
  // H
  'Hard Techno', 'Hard Trance', 'Hardcore', 'Hardstyle', 'Heavy Metal', 'Hip-Hop', 'House',
  'Hyper Techno',
  // I
  'Indie Pop', 'Indie Rock', 'Industrial', 'Italo-Disco',
  // J
  'Jazz', 'J-Pop', 'Jungle',
  // K
  'K-Pop', 'Kizomba',
  // L
  'Latin', 'Lo-Fi',
  // M
  'Melodic Techno', 'Metal', 'Minimal Techno',
  // N
  'New Wave', 'Nu-Disco',
  // O
  'Oriental', 'OST',
  // P
  'Phonk', 'Pop', 'Pop Rock', 'Progressive House', 'Psytrance', 'Punk',
  // R
  'R&B', 'Raï', 'Rap', 'Rap Français', 'Rawstyle', 'Reggae', 'Reggaeton', 'Rock',
  // S
  'Salsa', 'Ska', 'Slap House', 'Smooth Jazz', 'Soul', 'Soundtrack', 'Synthwave',
  // T
  'Tech House', 'Techno', 'Tekno', 'Trance', 'Trap', 'Trip Hop', 'Tropical House',
  // U
  'UK Drill', 'UK Garage', 'Uptempo',
  // V
  'Variété Française', 'Vaporwave', 'Video Game Music',
  // W
  'World',
  // Z
  'Zouk',
];

const DISCOGS_STYLES: string[] = [
  // Electronic, Club, House & Techno
  'Abstract', 'Acid', 'Acid House', 'Acid Jazz', 'Acid Techno', 'Acidcore', 'Afro House',
  'Afro Tech', 'Aggrotech', 'Ambient', 'Ambient Dub', 'Ambient House', 'Ambient Techno',
  'Amapiano', 'Balearic', 'Bass House', 'Bass Music', 'Bassline', 'Beatdown', 'Berlin-School',
  'Big Beat', 'Big Room', 'Big Room House', 'Bleep', 'Bounce', 'Brazilian Bass',
  'Brazilian Phonk', 'Breakbeat', 'Breakcore', 'Breaks', 'Broken Beat', 'Brostep',
  'Chicago House', 'Chillhop', 'Chillout', 'Chillstep', 'Chillwave', 'Chiptune',
  'Classic House', 'Classic Trance', 'Club', 'Clubbing', 'Color Bass', 'Complextro',
  'Crossbreed', 'Cyberpunk', 'Dark Ambient', 'Dark Electro', 'Dark Progressive',
  'Dark Techno', 'Darkpsy', 'Darksynth', 'Darkwave', 'Deep House', 'Deep Techno',
  'Deep Tropical', 'Detroit House', 'Detroit Techno', 'Digital Hardcore', 'Disco',
  'Disco House', 'Donk', 'Doomcore', 'Downtempo', 'Dream House', 'Dream Trance',
  'Drift Phonk', 'Driving Techno', 'Drone', 'Drum & Bass', 'Drum n Bass', 'Drumstep',
  'Dub', 'Dub Techno', 'Dubstep', 'Dungeon Synth', 'Dutch House', 'Early Hardcore',
  'Early Hardstyle', 'Early Rave', 'EBM', 'Electro', 'Electro Clash', 'Electro House',
  'Electro Swing', 'Electro-Industrial', 'Electroclash', 'Electronic-House', 'Electronica',
  'Electropop', 'Euphoric Hardstyle', 'Euro House', 'Euro-Disco', 'Euro-Trance', 'Eurobeat',
  'Eurodance', 'Experimental', 'Extratone', 'Festival', 'Festival House', 'Fidget House',
  'Filter House', 'Footwork', 'Forest Psy', 'Free Party', 'Freestyle', 'French House',
  'French Touch', 'Frenchcore', 'Full-On', 'Funky House', 'Future Bass', 'Future Funk',
  'Future Garage', 'Future House', 'Future Jazz', 'Future Rave', 'Futurepop', 'G-House',
  'Gabber', 'Garage House', 'Ghetto', 'Ghetto House', 'Ghettotech', 'Glitch', 'Glitch Hop',
  'Glitchcore', 'Goa Trance', 'Grime', 'Halftime', 'Hands Up', 'Hands-Up', 'Happy Hardcore',
  'Hard Dance', 'Hard House', 'Hard Techno', 'Hard Trance', 'Hard-Tek', 'Hardcore',
  'Hardgroove', 'Hardstep', 'Hardstyle', 'Hardtek', 'Hi-NRG', 'Hi-Tech', 'House',
  'Hyper Techno', 'Hyperpop', 'Hypnotic Techno', 'IDM', 'Illbient', 'Indie Dance',
  'Industrial', 'Industrial Hardcore', 'Industrial Techno', 'Italo Dance', 'Italo House',
  'Italo-Disco', 'Italodance', 'Jackin House', 'Jersey Club', 'Jump Up', 'Jumpstyle',
  'Jungle', 'Latin House', 'Leftfield', 'Liquid Drum & Bass', 'Liquid Funk', 'Lo-Fi',
  'Lo-Fi Beats', 'Lo-Fi House', 'Lounge', 'Mainstage', 'Mainstream Hardcore', 'Makina',
  'Melbourne Bounce', 'Melodic Deep', 'Melodic House', 'Melodic Techno', 'Melodic Trance',
  'Mental', 'Miami Bass', 'Microhouse', 'Millennium Hardcore', 'Minimal', 'Minimal House',
  'Minimal Techno', 'Moombahton', 'Moombahcore', 'Musique Concrète', 'Neo Trance',
  'Neurofunk', 'New Age', 'New Beat', 'New Wave', 'Nightcore', 'Noise', 'Nu-Disco',
  'Nu-Rave', 'Nu-Skool Breaks', 'Oldschool Hardcore', 'Organic House', 'Outrun',
  'Peak Time Techno', 'Phonk', 'Piano House', 'Power Electronics', 'Power Noise',
  'Progressive Breaks', 'Progressive House', 'Progressive Psytrance', 'Progressive Trance',
  'Psy-Trance', 'Psybient', 'Psychill', 'Psydub', 'Psytrance', 'Pumpin House', 'Raggatek',
  'Rave', 'Raw Techno', 'Rawstyle', 'Retrowave', 'Rhythmic Noise', 'Riddim', 'Rollers',
  'Schranz', 'Slap House', 'Slowburn', 'Soulful House', 'Space Ambient', 'Speed Garage',
  'Speed House', 'Speedcore', 'Splittercore', 'Stutter House', 'Synth-pop', 'Synthpop',
  'Synthwave', 'Tech House', 'Tech Trance', 'Techno', 'Tekno', 'Terror', 'Terrorcore',
  'Trapstep', 'Tribal', 'Tribal House', 'Tribe', 'Tribecore', 'Trip Hop', 'Tropical House',
  'UK Bass', 'UK Funky', 'UK Garage', 'UK Hardcore', 'Uplifting Trance', 'Uptempo',
  'Uptempo Hardcore', 'Vaporwave', 'Vocal House', 'Vocal Trance', 'Wave', 'Witch House',
  '2-Step', '8-Bit',

  // Rock, Metal, Punk & Alternative
  'AOR', 'Acid Rock', 'Acoustic', 'Acoustic Rock', 'Alternative Metal', 'Alternative Rock',
  'Anarcho-Punk', 'Arena Rock', 'Art Punk', 'Art Rock', 'Atmospheric Black Metal',
  'Avant-Garde Metal', 'Avantgarde', 'Beat', 'Beatdown Hardcore', 'Black Metal',
  'Blackgaze', 'Blues Rock', 'Brit Pop', 'Britpop', 'Classic Rock', 'Coldwave',
  'College Rock', 'Country Rock', 'Crossover', 'Crossover Thrash', 'Crust', 'Crust Punk',
  'Death Metal', 'Death-Doom', 'Deathcore', 'Deathrock', 'Desert Rock', 'Djent',
  'Doom Metal', 'Dream Pop', 'Drone Metal', 'Emo', 'Emotional Hardcore', 'Ethereal',
  'Folk Metal', 'Folk Punk', 'Folk Rock', 'Funk Metal', 'Funk Rock', 'Garage Punk',
  'Garage Rock', 'Glam', 'Glam Metal', 'Glam Rock', 'Goth Rock', 'Gothic Metal',
  'Gothic Rock', 'Grindcore', 'Groove Metal', 'Grunge', 'Hard Rock', 'Hardcore Punk',
  'Heavy Metal', 'Indie Folk', 'Indie Rock', 'Industrial Metal', 'Industrial Rock',
  'J-Rock', 'Krautrock', 'Math Rock', 'Mathcore', 'Melodic Black Metal',
  'Melodic Death Metal', 'Melodic Hardcore', 'Melodic Metalcore', 'Melodic Rock', 'Metal',
  'Metalcore', 'Midwest Emo', 'Mod', 'Neofolk', 'New Prog', 'No Wave', 'Noise Pop',
  'Noise Rock', 'Nu Metal', 'Oi', 'Pop Punk', 'Pop Rock', 'Post-Grunge', 'Post-Hardcore',
  'Post-Metal', 'Post-Punk', 'Post-Rock', 'Power Metal', 'Power Pop', 'Powerviolence',
  'Prog Rock', 'Progressive Metal', 'Progressive Rock', 'Psychedelic Rock', 'Psychobilly',
  'Pub Rock', 'Punk', 'Punk Rock', 'Rap Metal', 'Rap Rock', 'Rock & Roll', 'Rockabilly',
  'Screamo', 'Shoegaze', 'Ska Punk', 'Skate Punk', 'Sludge', 'Sludge Metal', 'Soft Rock',
  'Southern Rock', 'Space Rock', 'Speed Metal', 'Stoner Metal', 'Stoner Rock', 'Surf',
  'Surf Rock', 'Symphonic Black Metal', 'Symphonic Metal', 'Symphonic Rock', 'Technical Death Metal',
  'Thrash', 'Thrash Metal', 'Unplugged', 'Viking Metal', 'Visual Kei',

  // Pop & Francophone
  'Adult Contemporary', 'Art Pop', 'Ballad', 'Baroque Pop', 'Bedroom Pop', 'Bubblegum',
  'C-Pop', 'Cantopop', 'Chamber Pop', 'Chanson', 'Chanson Française', 'Chanson Québécoise',
  'City Pop', 'Dance', 'Dance-Pop', 'Enka', 'Europop', 'French Pop', 'Indie Pop',
  'J-Pop', 'K-Pop', 'Kayōkyoku', 'Light Music', 'Mandopop', 'Musette', 'Music Hall',
  'Nouvelle Scène', 'Novelty', 'Parody', 'Pop Française', 'Pop Rap', 'Rock Français',
  'Schlager', 'Shibuya-kei', 'Slam', 'Slow', 'Sophisti-Pop', 'Sunshine Pop', 'Teen Pop',
  'Trot', 'Variété', 'Variété Française', 'Vocal', 'Yé-Yé', 'Bal Musette', 'Accordéon',
  'Électro', 'Electro Française', 'Breton', 'Corse', 'Occitan', 'Basque', 'Alsacien',
  'Créole', 'Séga', 'Maloya', 'Shatta', 'Bouyon', 'Kompa', 'Compas',

  // Hip-Hop, Rap & Urban
  'Alternative Hip-Hop', 'Boom Bap', 'Bounce', 'Britcore', 'Brooklyn Drill', 'Cloud Rap',
  'Conscious', 'Conscious Hip-Hop', 'Crunk', 'Cut-up/DJ', 'Digicore', 'Dirty South',
  'Drill', 'East Coast Hip-Hop', 'Electro Rap', 'Emo Rap', 'French Drill', 'French Rap',
  'G-Funk', 'Gangsta', 'Gangsta Rap', 'Hardcore Hip-Hop', 'Hip Hop', 'Hip-House',
  'Horrorcore', 'Hyphy', 'Instrumental', 'Jazz Rap', 'Jazzy Hip-Hop', 'Lo-Fi Hip-Hop',
  'Memphis Rap', 'Nerdcore', 'Old School', 'Old School Hip-Hop', 'Plugg', 'Pluggnb',
  'Rage', 'Ragga HipHop', 'Rap', 'Rap Français', 'Screw', 'Southern Hip-Hop', 'Thug Rap',
  'Trap', 'Turntablism', 'UK Drill', 'Underground Hip-Hop', 'West Coast Hip-Hop',

  // Funk, Soul & R&B
  'Afrobeat', 'Alternative R&B', 'Bayou Funk', 'Boogie', 'Contemporary R&B', 'Deep Funk',
  'Doo Wop', 'Funk', 'Gogo', 'Gospel', 'Minneapolis Sound', 'Modern Soul', 'Motown',
  'Neo Soul', 'New Jack Swing', 'Northern Soul', 'P-Funk', 'Psychedelic Soul',
  'Quiet Storm', 'R&B', 'Rhythm & Blues', 'Soul', 'Southern Soul', 'Swingbeat',
  'UK Street Soul',

  // Jazz
  'Afro-Cuban Jazz', 'Avant-garde Jazz', 'Bebop', 'Big Band', 'Bop', 'Bossa Nova',
  'Cape Jazz', 'Contemporary Jazz', 'Cool Jazz', 'Crossover Jazz', 'Dark Jazz', 'Dixieland',
  'Easy Listening', 'Free Funk', 'Free Improvisation', 'Free Jazz', 'Fusion', 'Gypsy Jazz',
  'Hard Bop', 'Jazz Manouche', 'Jazz-Funk', 'Jazz-Rock', 'Latin Jazz', 'Modal', 'Nu Jazz',
  'Post Bop', 'Ragtime', 'Smooth Jazz', 'Soul-Jazz', 'Space-Age', 'Stride', 'Swing',
  'Third Stream', 'Vocal Jazz',

  // Reggae, Caribbean & Dancehall
  'Calypso', 'Dancehall', 'Dembow', 'Dub Poetry', 'Junkanoo', 'Lovers Rock', 'Mento',
  'Ragga', 'Reggae Gospel', 'Reggae-Pop', 'Rocksteady', 'Roots Reggae', 'Ska', 'Soca',
  'Steel Band', 'Zouk',

  // Classical & Orchestral
  'Baroque', 'Cello', 'Chamber Music', 'Choral', 'Contemporary', 'Contemporary Classical',
  'Early', 'Impressionist', 'Medieval', 'Minimalism', 'Minimalist', 'Modern',
  'Modern Classical', 'Neo-Classical', 'Neo-Romantic', 'Opera', 'Operetta', 'Oratorio',
  'Orchestral', 'Piano', 'Post-Modern', 'Renaissance', 'Romantic', 'Serial', 'Solo Piano',
  'Symphonic', 'Twelve-tone', 'Violin',

  // Latin & Lusophone
  'Afro-Cuban', 'Axé', 'Bachata', 'Baião', 'Baile Funk', 'Banda', 'Batucada', 'Beguine',
  'Bolero', 'Boogaloo', 'Candombe', 'Cha-Cha', 'Champeta', 'Charanga', 'Choro', 'Corrido',
  'Cumbia', 'Danzon', 'Descarga', 'Flamenco', 'Forró', 'Funk Carioca', 'Guaguancó',
  'Guajira', 'Guaracha', 'Lambada', 'Latin Pop', 'Mambo', 'Mariachi', 'Merengue', 'MPB',
  'Norteño', 'Nueva Cancion', 'Pachanga', 'Plena', 'Ranchera', 'Reggaeton', 'Rumba',
  'Salsa', 'Samba', 'Son', 'Son Montuno', 'Tango', 'Tejano', 'Timba', 'Trova', 'Vallenato',

  // Blues
  'Acoustic Blues', 'Chicago Blues', 'Country Blues', 'Delta Blues', 'East Coast Blues',
  'Electric Blues', 'Harmonica Blues', 'Hill Country Blues', 'Jump Blues', 'Louisiana Blues',
  'Modern Electric Blues', 'Piano Blues', 'Piedmont Blues', 'Texas Blues',

  // Oriental, Middle East, North Africa, World, Folk & Country
  'African', 'Afro-Fusion', 'Afro-Pop', 'Afrobeats', 'Americana', 'Andalusian', 'Andean',
  'Appalachian Music', 'Arabesque', 'Arabic', 'Arabic Pop', 'Balkan', 'Belly Dance',
  'Bhangra', 'Bikutsi', 'Bluegrass', 'Bollywood', 'Cajun', 'Canzone Napoletana',
  'Carnatic', 'Celtic', 'Celtic Folk', 'Celtic Punk', 'Celtic Rock', 'Chaâbi', 'Chacarera',
  'Country', 'Coupé-Décalé', 'Dabke', 'Darbuka', 'Fado', 'Folk', 'Galician', 'Gamelan',
  'Ghazal', 'Gnawa', 'Gqom', 'Griot', 'Gypsy', 'Hawaiian', 'Hebrew', 'Highlife',
  'Hindustani', 'Honky Tonk', 'Indian Classical', 'Iranian', 'Irish', 'Khaliji', 'Kizomba',
  'Klezmer', 'Kuduro', 'Laïkó', 'Maghreb', 'Mahraganat', 'Makossa', 'Maqam', 'Marimba',
  'Mbalax', 'Mediterranean', 'Middle Eastern', 'Modern Country', 'Mongolian',
  'Musique Orientale', 'Native American', 'Ndombolo', 'Nordic', 'Oriental', 'Oud',
  'Outlaw Country', 'Pacific', 'Persian', 'Polka', 'Qawwali', 'Raï', 'Rebetiko', 'Romani',
  'Scottish', 'Sea Shanties', 'Sephardic', 'Singer-Songwriter', 'Soukous', 'Sufi',
  'Taarab', 'Tarab', 'Turkish', 'Turkish Pop', 'Tuvan', 'Viking Folk', 'Volksmusik',
  'Western Swing', 'World', 'World Fusion', 'Zouglou', 'Zydeco',

  // Stage & Screen, Mood, Eras & Non-Music
  'Anime', 'Audiobook', 'Brass Band', 'Cabaret', 'Christmas', 'Cinematic', 'Comedy',
  'Dialogue', 'Educational', 'Epic', 'Field Recording', 'Film Score', 'Fitness', 'Holiday',
  'Interview', 'Marches', 'Meditation', 'Military', 'Musical', 'Noël', 'Nursery Rhymes',
  'Oldies', 'OST', 'Party', 'Pipe & Drum', 'Podcast', 'Poetry', 'Radioplay', 'Relaxation',
  'Retro', 'Score', 'Sleep', 'Soundtrack', 'Speech', 'Spoken Word', 'Story', 'Study',
  'Theme', 'Therapy', 'Trailer Music', 'Video Game Music', 'Workout',
  '70s', '80s', '90s', '2000s', '2010s', 'Années 70', 'Années 80', 'Années 90', 'Années 2000',
];

function buildUniqueGenres(): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const g of [...PRIMARY_DISCOGS_GENRES, ...POPULAR_GENRES, ...DISCOGS_STYLES]) {
    const k = g
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase();
    if (!seen.has(k)) {
      seen.add(k);
      out.push(g);
    }
  }
  return out;
}

export const ALL_DISCOGS_GENRES: string[] = buildUniqueGenres();

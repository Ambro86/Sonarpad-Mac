Changelog

Versione 0.5.8 - 15 dicembre 2026

1. Il primo documento nuovo si chiama «Senza titolo». Se ne apri altri, la numerazione parte da «Senza titolo 2». Dopo aver chiuso o salvato tutti i documenti senza nome, il successivo si chiama di nuovo «Senza titolo».

2. Quando salvi un file da SonarMusic o SonarTube, il pulsante «Annulla» riceve subito il focus per facilitare l’uso con VoiceOver. Puoi interrompere il download o la conversione anche premendo Esc.

3. Se il catalogo delle voci Microsoft è incompleto o non si scarica, Sonarpad aggiunge le voci mancanti dal catalogo integrato. Così puoi ritrovare anche Elsa nelle impostazioni.

Versione 0.5.7 - 13 dicembre 2026

1. Quando TMDB riconosce un film o una serie di animazione, Sonarpad cerca automaticamente il titolo su AniList. Gemini usa le illustrazioni dei personaggi per riconoscere chi appare in scena. Se il titolo è incerto o mancano le immagini, l’audiodescrizione prosegue normalmente.
2. Il menu Modifica offre Annulla, Ripeti, Taglia, Copia, Incolla e Seleziona tutto.
3. Le categorie dei podcast e le opzioni di velocità, tono e volume della voce usano la lingua dell’interfaccia.
4. Nelle impostazioni puoi scegliere il fine riga Unix (LF) o Windows (CRLF) per salvare i file di testo. Unix è il valore predefinito. In apertura vengono riconosciuti anche i fine riga Windows e Mac classico.
5. Ripristinati la riproduzione e il download in SonarTube e SonarMusic.
6. Aggiunto DailyEmotion. Con la stessa interfaccia di SonarTube puoi cercare video e canali, aggiungerli ai preferiti e riprodurre o scaricare i video.
7. In Crea audiodescrizione puoi dare a Gemini istruzioni facoltative. Ad esempio, «Descrivi soprattutto gli abiti» oppure «Soffermati sugli sguardi tra i personaggi». Per un evento sportivo puoi chiedere «Descrivi soprattutto le azioni di gioco». Puoi anche indicare lo stile, ad esempio «Usa un linguaggio più semplice» o «Usa un tono meno formale». Lascia il campo vuoto per ottenere un’audiodescrizione come prima. Sonarpad ricorda le istruzioni anche dopo il riavvio e anche se chiudi la finestra senza avviare la creazione. Puoi modificarle o cancellarle in qualsiasi momento.

Versione 0.5.6 - 16 novembre 2026

1. Audiodescrizioni con cast e foto da TMDB: inserisci il titolo del film o della serie e, facoltativamente, l’anno; scegli la produzione, la stagione e l’episodio. Gemini riceve nomi e foto degli attori come aiuto al riconoscimento, senza considerarli identificazioni certe. Conservando il catalogo salvi i link delle foto, che saranno recuperate ai successivi utilizzi. Per i contenuti animati l’audiodescrizione non può utilizzare questo servizio, in quanto fornisce le foto dei doppiatori, che non aiuterebbero a riconoscere i personaggi dei cartoni animati. L'implementazione di questo sistema non garantisce che i personaggi siano riconosciuti al 100%, in quanto a volte TMDB non fornisce le foto di tutti i personaggi del cast. Tuttavia aumenta enormemente l'affidabilità di riconoscimento.

2. **Novità: voci Gemini in tutto Sonarpad!** Voci naturali ed espressive, vicine alla voce umana, per creare audiolibri e audiodescrizioni, leggere notizie, libri e documenti e usare la sintesi vocale nelle funzioni del programma. Puoi scegliere Sonarpad AI con il tuo codice di accesso oppure la tua chiave API Gemini personale.

3. Sincronizzazione cloud: aggiunti i preferiti SonarMusic tra Windows, Mac e mobile, inclusi brani, album, artisti e playlist. Le liste esistenti vengono unite e le rimozioni esplicite vengono sincronizzate.

4. Podcast: aggiunta la sincronizzazione dei segnalibri automatici e del punto di ascolto tra Windows, Mac e mobile, anche quando Windows riproduce un episodio dalla cache. Le posizioni più vecchie non sovrascrivono quelle più recenti; anche il completamento e la rimozione di un segnalibro vengono sincronizzati.

Versione 0.5.5 - 12 novembre 2026

Corretto Apri nella ricerca di luoghi e attività: il luogo selezionato viene aperto nell'editor al primo tentativo, con il cursore all'inizio. Migliorata anche la gestione delle finestre di ricerca e dei risultati e il passaggio tra le pagine.

Corretta l’apertura di Sincronizzazione cloud dal menu File: la finestra di sincronizzazione ora viene richiamata correttamente.

Versione 0.5.4 - 11 novembre 2026

1. Aggiunta la sincronizzazione cloud tra Windows, Mac e mobile: radio e TV preferite, fonti personali e cartelle delle notizie, podcast e preferiti SonarTube, con collegamento tramite codice temporaneo. Gli articoli preferiti sono conservati dove supportati. Sincronizzazione manuale con gestione delle eliminazioni e log diagnostici. Sono sincronizzate anche le preferenze compatibili dei moduli, inclusi tipo di ricerca, città del meteo e tipo di taglio, con controlli separati per raccolte e preferenze e un limite di 32 KB per le preferenze. Procedura guidata semplificata: al primo accesso si sceglie se iniziare o inserire un codice; sui dispositivi collegati compaiono le azioni di sincronizzazione. Le opzioni sono separate. Corretto un errore di sincronizzazione causato dalla voce interna Articoli preferiti, che ora resta locale e non viene trattata come fonte RSS. Sincronizzazione automatica in background all’apertura e durante l’uso, con aggiornamenti raggruppati dopo le modifiche. La finestra cloud mostra lo stato e l’ultima sincronizzazione. Se il server non risponde, l’app resta utilizzabile: nessun avviso automatico, errore nel log e nuovi tentativi con attese crescenti. La sincronizzazione delle preferenze trasferisce anche l’attivazione Sonarpad agli altri dispositivi collegati, senza reinserire il codice.

2. SonarTube è il nuovo nome di Riproduci audio da streaming e mantiene le stesse funzionalità già conosciute. Nelle ricerche YouTube è possibile scegliere Tutti, Video, Playlist, Canali, Corsi o Podcast; la scelta viene ricordata e non modifica l’apertura degli indirizzi diretti.

3. Trascrizione audio e video più rapida sui Mac compatibili, con un nuovo motore ottimizzato per la CPU. Sui Mac Apple Silicon nativi viene usata l’accelerazione Metal, con ritorno automatico alla CPU in caso di problemi. I Mac Intel e l’esecuzione tramite Rosetta usano la CPU. Sono mantenuti la scelta della lingua e del modello, i riferimenti temporali, l’avanzamento e l’annullamento. Catalina e i sistemi precedenti a macOS 13.3 continuano a usare il motore precedente, disponibile anche come ripiego automatico in caso di problemi. Il nuovo motore scarica il proprio modello al primo utilizzo e lo riutilizza nelle trascrizioni successive.

4. Ampliato il catalogo delle radio, rendendolo più ricco e completo, con gestione delle pagine dei risultati e dei duplicati.

5. Aggiunta la funzione Taglia file media: permette di ritagliare file audio e video, ascoltare in anteprima i tagli, dividere il file in più parti, eliminare o ripristinare segmenti e unire quelli mantenuti. È possibile anche ruotare il video e aggiungere una traccia audio, regolando separatamente il volume originale e quello della nuova traccia, con ripetizione opzionale. Taglia file media migliorato: le parti eliminate vengono saltate anche durante gli spostamenti e le anteprime e sono annunciate come eliminate. Aggiunta un’area comandi per usare i tasti senza Option o Command, con guida F1, scorciatoie indicate sui pulsanti e selezione delle parti con annuncio vocale. Tempi espressi in ore, minuti e secondi, regolazione diretta dei tagli e controlli della traccia aggiunta mostrati solo quando servono. Salvataggio in più formati audio e video con nome proposto e suffisso localizzato; conferma prima di chiudere un lavoro non salvato o interrompere un’esportazione. Taglia file media: aggiunti salvataggio e riapertura dei progetti Sonarpad (.sonarcut) per riprendere il lavoro senza ricomprimere il file, tasti GoldWave opzionali ([ inizio, ] fine, Canc per eliminare la selezione anche nel taglio avanzato) e Annulla marcatori (Option+0, oppure 0 nell’area comandi), che conserva i tagli applicati e la posizione di ascolto. Le opzioni GoldWave e di sovrascrittura vengono ricordate. Il salvataggio può sostituire l’originale con conferma e copia di sicurezza; anche i file di destinazione già esistenti vengono protetti da una copia di sicurezza.

6. Audiodescrizioni allineate alle recenti migliorie di Windows: aggiunta l’opzione, disattivata per impostazione predefinita, per descrivere durante vocalizzazioni non verbali solo dopo verifica dell’IA, mantenendo protetti i dialoghi. Aggiunti tono della voce e volume del film, memorizzati nei progetti, con anteprima del mix quando si regola il volume originale. Migliorata la ripresa dei lavori interrotti, anche con segmenti di compatibilità: vengono conservate le parti già analizzate, le verifiche delle vocalizzazioni e i riferimenti temporali visivi. Se il video preparato non è compatibile, il checkpoint viene conservato senza ricominciare da zero.

7. Aggiunta nel menu Aiuto la voce Invia diagnostica: consente di inviare via email allo sviluppatore il log e il testo della segnalazione, indicando il proprio nome e un’email facoltativa per essere ricontattati. Non è più necessario cercare manualmente il log nella cartella Application Support.

8. Aggiunto Unisci file media in Strumenti → Multimedia (Option+Shift+Y): unisce più file audio o video nell’ordine scelto, con pulsanti per aggiungere, rimuovere e riordinare i file, scelta del formato di destinazione, avanzamento reale e annullamento. I video possono essere uniti anche in un unico file audio. Etichette uniformate a Converti cartella, campo Cartella da convertire separato dal pulsante di scelta e finestre di conferma localizzate.

9. Aggiunti Audiolibri in batch in Strumenti → Lettura e contenuti: aggiunta di documenti o di una cartella, rimozione dei file dalla coda, scelta della cartella di destinazione e dei formati MP3, M4B, M4A e WAV. Usa la voce e le impostazioni vocali già configurate, crea un audiolibro per documento, può creare sottocartelle e protegge sempre i file esistenti aggiungendo un numero al nome. Include avanzamento reale, annullamento, riepilogo dei risultati e prosecuzione dopo gli errori dei singoli documenti. Riutilizza la cache e i tentativi di recupero delle voci Microsoft.

10. Aggiunto Registra podcast in Strumenti → Multimedia: registra il microfono, l’audio di sistema o entrambi, con scelta del microfono, volumi separati, pausa e ripresa senza silenzi aggiunti e salvataggio in MP3, M4A o WAV. Include tempo registrato, annunci VoiceOver, avanzamento del salvataggio con percentuale e conferme localizzate prima di interrompere un lavoro. Le tracce vengono conservate se il salvataggio non riesce. L’audio di sistema richiede macOS 13 o successivo; il microfono resta disponibile anche sulle versioni precedenti supportate, compresa Catalina.

11. Aggiunta la possibilità di aprire più documenti e passare da uno all’altro con Command+< (Command+> per tornare indietro), oppure dal menu Finestra. File include Nuovo documento e Chiudi documento. Ogni documento conserva testo, modifiche e posizione di lettura; all’uscita vengono controllate le modifiche non salvate di tutti i documenti.

12. Aggiunto SonarMusic in Multimedia: ricerca di brani, album, artisti, playlist e video musicali, con suggerimenti visibili solo dopo aver scritto, navigazione e paginazione dei risultati. Per i brani sono disponibili riproduzione, salvataggio, trascrizione e audiodescrizione con IA tramite gli strumenti multimediali esistenti.

13. Velocizzata l’apertura dei video YouTube e dei brani SonarMusic, con tentativi automatici alternativi se il primo metodo non riesce.

14. Migliorate le audiodescrizioni: attivando la lettura dei testi sullo schermo, vengono letti anche i titoli di coda che Gemini riesce a identificare.

15. Migliorata la sincronizzazione delle audiodescrizioni: corretto un problema per cui, dopo lunghi tratti senza spazio per la narrazione, Gemini poteva continuare a descrivere scene precedenti anziché seguire quella attuale.

16. Audiodescrizioni: se una frase non entra nello spazio disponibile, Sonarpad prova a rigenerarla con la velocità della sintesi aumentata del 10% o, se necessario, del 15%, verificando la durata reale. La velocità viene salvata solo per quella descrizione e mantenuta nelle modifiche, nelle anteprime e nelle esportazioni successive; le altre frasi restano invariate.

17. Audiodescrizioni: ridotta a 1,5 secondi la pausa minima richiesta. Sonarpad può così produrre più descrizioni, anche nelle pause brevi che prima non venivano utilizzate.

18. Audiodescrizioni: recupero delle frasi escluse per mancanza di spazio verificando la durata reale della sintesi e, se necessario, aumentando la velocità della voce del 10% o al massimo del 15%. Le descrizioni già inserite e i dialoghi restano protetti; la velocità viene conservata nel progetto per la singola frase.

19. Aggiunta la traduzione integrale in tedesco di Sonarpad per macOS: interfaccia, menu, calendario, audiodescrizioni, notizie, strumenti multimediali e changelog. La lingua è selezionabile nelle impostazioni.

20. Nella sezione Pagine Bianche aggiunta la ricerca per numero.

21. Cerca luoghi e attività è ora disponibile in tutte le lingue, con risultati internazionali, descrizioni, valutazioni, numero di recensioni, orari di apertura e sito web, quando disponibili. Nell’interfaccia italiana sostituisce Pagine Bianche e Gialle, mantenendone anche i risultati, la ricerca nominativi e la ricerca per numero di telefono. Nelle altre lingue è disponibile solo la ricerca di luoghi e attività.

22. Audiodescrizioni AI: aggiunta l’opzione «Consenti audiodescrizioni durante i dialoghi e la telecronaca», disattivata per impostazione predefinita. È utile soprattutto per partite di calcio, incontri di wrestling e altri eventi sportivi in cui la telecronaca continua lasciava poco o nessuno spazio alle descrizioni di Sonarpad, ma anche per i video musicali. Attivandola, le descrizioni possono essere inserite anche durante il parlato o il canto, senza sovrapporsi tra loro. La scelta viene conservata nel progetto anche per le modifiche e le rigenerazioni successive. Se disattivata, rimane invariata la normale protezione dei dialoghi.

Versione 0.5.2 - 12 ottobre 2026

Voci Edge, audiodescrizioni e affidabilità

1. Edge più aggiornato. Sonarpad prova prima il nuovo collegamento di Microsoft Edge, che nei test ha generato audio correttamente. Se non è disponibile, prova il collegamento precedente. La voce scelta rimane la stessa.

2. Meno interruzioni. Se Edge rifiuta una richiesta, risponde con HTTP 403 o la connessione si interrompe, Sonarpad tenta di recuperare automaticamente. Per i limiti temporanei del servizio (HTTP 429) aspetta più a lungo e rispetta l'eventuale attesa indicata da Microsoft. Durante le operazioni lunghe puoi sempre premere Stop o Annulla.

3. Frasi complete, senza ricominciare tutto. Sonarpad controlla che ogni frase sia arrivata fino alla fine. Se manca la conferma finale (`turn.end`) o l'audio è vuoto, incompleto o danneggiato, scarta soltanto quella parte e prova a rigenerarla. I blocchi già riusciti vengono conservati, anche negli audiolibri. Le audiodescrizioni mantengono fino a 8 sintesi contemporanee. I controlli coprono anche le voci lituane, i testi modificati dal dizionario e i limiti di lunghezza delle frasi.

4. Diagnostica più chiara. Nei log puoi vedere se l'audio è stato prodotto dal nuovo collegamento Edge o da quello precedente. Una connessione aperta non viene confusa con una sintesi riuscita.

5. Prove voce più pratiche. Le prove nelle impostazioni delle audiodescrizioni si possono interrompere; quando ne avvii una nuova, quella precedente si ferma. Migliorati anche il recupero della lettura, la verifica dell'audio prima dell'ascolto e il riutilizzo delle sole parti complete.

6. Audiodescrizioni più resistenti agli imprevisti. Sonarpad gestisce meglio alcune risposte inattese di Gemini e le sessioni scadute. Se una richiesta Sonarpad AI è già in corso, ne attende il risultato invece di avviarne un'altra. L'annullamento non produce più falsi errori.

7. Recupero dei video difficili. Quando i tempi del video sono irregolari, Sonarpad prova piccole correzioni solo se il percorso normale non funziona. Nei casi più complessi prepara una copia adatta all'analisi, mantenendo la traccia audio originale per i dialoghi. Anche i file audio danneggiati possono essere recuperati, quando possibile, con FFmpeg, senza cambiare il comportamento dei file sani.

8. Un'ultima possibilità per le descrizioni. Se nessuna descrizione riesce a entrare negli spazi disponibili, Sonarpad può proporre la modalità Breve. Soltanto con un ulteriore consenso esplicito può utilizzare una soluzione che sovrappone la voce ai dialoghi, abbassando il volume originale. Il normale sistema di analisi rimane invariato.

Versione 0.5.0 - 22 settembre 2026

Audiodescrizioni, Strumenti e conversione batch

1. Portate su macOS le più recenti migliorie del motore di audiodescrizione della versione Windows, con maggiore robustezza del bridge Gemini, migliore gestione dei segmenti video problematici e controlli più affidabili durante analisi e riesportazione.

2. In “Crea audiodescrizione con IA” è ora possibile scegliere tra “Usa la mia chiave API Gemini” e “Usa il servizio Sonarpad AI”. Le due credenziali restano memorizzate separatamente: cambiare modalità non cancella né la chiave personale né il codice Sonarpad AI.

3. Quando si usa Sonarpad AI viene mostrato anche il credito attuale in un campo di sola lettura, con i controlli per mostrare il codice e richiederne uno nuovo.

4. Se il file contiene più tracce audio, Sonarpad chiede quale traccia analizzare prima di creare l’audiodescrizione. La scelta viene conservata nel progetto ed è rispettata anche nelle operazioni successive.

5. Aggiunta l’opzione per riconoscere i testi importanti presenti sullo schermo e tenerne conto nella generazione delle descrizioni.

6. È ora possibile scegliere facoltativamente di creare anche un video finale con l’audiodescrizione, oltre al normale output audio. Migliorata inoltre la gestione dei contenitori e dei timestamp nei casi in cui sia necessario un formato alternativo.

7. Migliorato il ducking dell’audio originale: l’abbassamento e il ripristino del volume attorno alla voce narrante sono più graduali, con pre-duck e rilascio più morbidi.

8. In “Modifica progetto audiodescrittivo” è stato aggiunto “Rianalizza segmento”. Il comando lavora sulla descrizione selezionata e usa automaticamente l’ultima modalità IA scelta nelle impostazioni globali, come nella versione Windows.

9. L’editor dei progetti permette ora di modificare più descrizioni una dopo l’altra senza applicarle subito. Le modifiche restano in memoria passando tra i segmenti o usando la ricerca; premendo “Applica” vengono controllate e applicate tutte insieme. Se anche una sola descrizione non entra nel silenzio disponibile, non viene applicata nessuna modifica e Sonarpad riporta alla descrizione da correggere.

10. Corretto il percorso di salvataggio quando si crea una seconda audiodescrizione senza chiudere la finestra: scegliendo un nuovo file sorgente viene ora proposto il percorso relativo al nuovo file e non quello usato in precedenza.

11. Aggiunta nelle impostazioni l’opzione “Raggruppa il menu Strumenti per categoria”. Quando è attiva, Strumenti viene organizzato nelle categorie “Lettura e contenuti”, “Multimedia” e “Utilità”; disattivandola torna il menu piatto.

12. Nell’Enciclopedia Treccani è stato rimosso dall’interfaccia accessibile il controllo dei risultati vuoto che compariva prima di effettuare una ricerca. Il controllo viene mostrato solo quando esistono risultati selezionabili.

13. Aggiunto “Converti cartella…” in Strumenti > Multimedia. È possibile convertire in massa un’intera cartella usando gli stessi formati e parametri di “Converti media”, ad esempio convertendo molti file WMA in MP3 con una sola operazione.

14. La conversione di cartelle mostra l’avanzamento file per file, propone la sottocartella “Convertiti”, mantiene i nomi di base dei file, riepiloga eventuali errori e protegge da sovrascritture accidentali o collisioni tra nomi di destinazione.

15. Aggiunta un’impostazione, attiva per impostazione predefinita, che durante l’avanzamento o il riavvolgimento nei contenuti multimediali annuncia sia il tempo corrente sia la durata totale in forma naturale, ad esempio “1 minuto e 10 secondi di 1 ora, 10 minuti e 10 secondi”. Disattivandola, Sonarpad continua ad annunciare soltanto il tempo corrente come nelle versioni precedenti.

16. Durante la riproduzione, Option+I annuncia in qualsiasi momento soltanto la durata totale del contenuto in forma naturale. Il comando funziona indipendentemente dall’impostazione che aggiunge la durata agli annunci di avanzamento e riavvolgimento; per le dirette viene annunciato che il contenuto è in diretta.

17. In Crea audiodescrizione con IA, motore e voce non occupano più la finestra principale. Il nuovo pulsante “Regola voce” apre una finestra dedicata con motore, voce, velocità e volume, oltre al test della voce; le scelte vengono salvate per le audiodescrizioni. Se la finestra non viene mai usata, velocità e volume continuano a ereditare le impostazioni generali come prima.

18. In “Riproduci media da streaming” i risultati video mostrano ora anche la durata oltre al titolo. In “Converti cartella” le etichette sono state rese più chiare con “Scegli cartella da convertire” e “Cartella di destinazione”; durante una conversione è inoltre disponibile “Interrompi conversione”, che termina immediatamente FFmpeg, elimina l’eventuale file parziale corrente e non avvia i file successivi.

19. Aggiunta una protezione di fallback per sorgenti con audio multicanale problematico (ad esempio 5.1, 6.1 o 7.1): la pipeline normale resta invariata e viene usata come prima; solo se il WAV interno risulta illeggibile, con formato inatteso o con frame PCM non allineati, Sonarpad rigenera automaticamente quel passaggio in stereo 48 kHz e riprova, evitando errori di finalizzazione senza modificare i file che già funzionano.

20. All’avvio di una conversione singola o di una conversione di cartella, VoiceOver annuncia ora “Conversione iniziata”, così è possibile sapere subito che il processo è partito senza spostarsi fino all’indicatore di avanzamento.

21. Migliorata l’affidabilità delle fonti RSS: se il feed originale di una testata fallisce o non restituisce articoli, Sonarpad prova automaticamente un feed Google News limitato al sito della stessa testata e nella lingua Notizie selezionata. Il feed originale resta memorizzato e continua ad avere la priorità; il fallback copre anche Il Giornale e le principali URL tecniche dei feed.

22. Corretto un problema su macOS per cui, chiudendo un documento modificato e scegliendo “Non salvare”, la richiesta di salvataggio poteva comparire una seconda volta. Sonarpad ora ricorda la conferma già data per l’evento di chiusura corrente e mostra la domanda una sola volta.


23. Le “Testate della comunità” mostrano ora sempre tutte le testate disponibili per la lingua selezionata, anche quelle già presenti nella libreria. Le testate già importate sono contrassegnate come “Già importata”; selezionandone una viene chiesto se sostituirla. La sostituzione aggiorna la stessa voce senza creare duplicati e conserva l’eventuale cartella in cui l’utente l’aveva organizzata.

24. Aggiunto “Vai alla data” nei Podcast e in RaiPlay Sound, riprendendo il comportamento della versione mobile. Nei Podcast la voce compare all’inizio del sottomenu solo quando sono disponibili date reali del feed; scegliendo una data viene mostrato l’elenco completo degli episodi di quel giorno, anche oltre i primi 30 del menu. In RaiPlay Sound compare un pulsante contestuale “Vai alla data” quando i contenuti hanno una data. I selettori mostrano direttamente le sole date disponibili, senza etichette ridondanti, per una navigazione più pulita con VoiceOver.

25. Nel player multimediale sono state aggiunte le scorciatoie Home e Fine: Home, oppure Fn + Freccia sinistra sui MacBook, porta all’inizio del file; Fine, oppure Fn + Freccia destra, porta a 5 secondi dalla fine. Le normali frecce sinistra e destra continuano a usare il salto configurato.

26. Aggiunta la funzione “Audiodescrizioni Sonarpad”, disponibile dal menu Strumenti > Multimedia per ascoltare e scaricare i film audiodescritti con Sonarpad. La finestra permette di cercare nell’intero catalogo, consultare le audiodescrizioni più recenti e aprire “Tutte le audiodescrizioni” con navigazione per cartelle. La funzione è disponibile quando è configurato il codice Sonarpad per le funzionalità aggiuntive.

Per questa funzione ringrazio Nicolò La Ferla, che mi ha fornito lo spazio dove conservare i film audiodescritti e Chiara Schiroli, che gestisce quotidianamente il gruppo dove vengono condivise le audiodescrizioni.

27. Nei “Recenti” di Audiodescrizioni Sonarpad viene ora rispettato il raggruppamento del catalogo per cartelle, come su Windows e mobile: una serie con molte puntate recenti compare come una sola cartella, che può essere aperta per visualizzare gli episodi al suo interno.

28. In Audiodescrizioni Sonarpad, quando un film o una puntata dispone di una trama nel catalogo, VoiceOver la legge subito dopo il titolo, come nella versione Windows. Nei Recenti la data resta annunciata dopo la trama.

29. In Audiodescrizioni Sonarpad, se anche una cartella del catalogo dispone di una trama, VoiceOver la legge dopo l’annuncio “cartella”, ad esempio “Il Trono di Spade - cartella - Trama: …”.

Versione 0.4.0 - 3 settembre 2026

Audiodescrizione con IA — nuova funzione principale

- Aggiunto direttamente nel menu Strumenti il modulo “Crea audiodescrizione con IA”. Sonarpad analizza l’audio per individuare gli spazi liberi dai dialoghi, genera le descrizioni con Gemini e usa i motori vocali già presenti nel programma, evitando di parlare sopra le battute.

- Migliorata la sincronizzazione tra ciò che accade nel video e le descrizioni, con controlli automatici sui tempi generati da Gemini.

- “Attiva pause estese” è deselezionata per impostazione predefinita. Può essere attivata nei contenuti con molti dialoghi o poco spazio disponibile per permettere l’inserimento di descrizioni altrimenti troppo lunghe.

- È possibile provare a riconoscere i personaggi e usare i loro nomi. I cataloghi dei personaggi possono essere mantenuti tra gli episodi di una serie per migliorare la continuità.

- È possibile salvare il progetto, modificare in seguito le descrizioni e riesportare senza dover rigenerare tutto con Gemini.

- Se il lavoro viene interrotto, Sonarpad conserva i progressi e permette di continuare l’audiodescrizione. In caso di quota Gemini esaurita è possibile attendere, cambiare modello oppure interrompere senza perdere il lavoro già completato.

- La finestra permette di scegliere lingua, livello di dettaglio, modello Gemini, motore e voce e ricorda le preferenze utilizzate. Il modulo è disponibile nelle lingue supportate da Sonarpad per Mac.

- Durante la generazione l’interfaccia mostra avanzamento, stato corrente e pulsante Annulla; al termine l’MP3 può essere aperto direttamente nel player interno.

- Migliorata la compatibilità con i video MKV: Sonarpad gestisce in modo più affidabile timestamp irregolari o mancanti e, quando possibile, ignora i pacchetti corrotti senza interrompere l’audiodescrizione.

- Corretto un problema che poteva far fallire l’esportazione finale in MP3 con video contenenti audio multicanale, ad esempio Dolby 5.1. Sonarpad converte automaticamente l’audio multicanale in stereo quando necessario per la codifica MP3.

- Quando il video contiene più tracce audio, prima di iniziare Sonarpad chiede quale traccia utilizzare. La casella combinata accessibile si può cambiare con le frecce; OK avvia l’audiodescrizione con la traccia scelta, mentre Annulla chiude la finestra e riporta il focus all’editor di Sonarpad.

- Aggiunta la casella “Mostra chiave API” accanto alla chiave Gemini. La chiave resta nascosta per impostazione predefinita e viene mostrata solo temporaneamente quando la casella è attiva; riaprendo la finestra torna sempre nascosta.

Audiodescrizioni e contenuti online

- “Crea audiodescrizione con IA” è disponibile anche per i video aperti tramite streaming e per i contenuti on demand compatibili di RaiPlay, Rai Audiodescrizioni e La7 Play.

YouTube e streaming

- Migliorata sensibilmente l’esperienza di YouTube, velocizzando la ricerca e la navigazione e ripristinandone il corretto funzionamento.

- Le opzioni di qualità video sono ora localizzate: al posto del valore tecnico “best” viene mostrata una voce comprensibile nella lingua dell’interfaccia, ad esempio “Migliore” in italiano.

- Sonarpad ricorda l’ultimo formato scelto in Salva media. Se, ad esempio, si sceglie MP4, alla successiva apertura MP4 rimane preselezionato.

La7 Play

- Aggiunto il modulo La7 Play, che permette di cercare e riascoltare i programmi già andati in onda.

Ringraziamenti

- Un grande ringraziamento a Leonardo Graziano e Tiziano Ferraro, che hanno testato a fondo la funzione Audiodescrizione con IA e Sonarpad in generale, contribuendo in modo prezioso al suo miglioramento.

- Un grande ringraziamento anche al gruppo Tecnologia Accessibile per il supporto, i test e i suggerimenti.

Versione 0.3.1 - 16 luglio 2026

- Corretto un problema che impediva l’avvio di Sonarpad quando il menu Radio conteneva preferiti, a causa di identificatori di menu non validi in wxWidgets.

- Sonarpad è ora disponibile anche in francese, spagnolo, portoghese, ceco e polacco, oltre che in italiano e inglese.

- Aggiunta un’impostazione separata per la Lingua notizie. Questa impostazione è indipendente dalla lingua dell’interfaccia e permette di utilizzare fonti e servizi dedicati alla lingua scelta.

- Aggiunta la Biblioteca digitale di BDCiechi. Gli utenti iscritti possono accedere con le proprie credenziali, consultare le ultime novità o il catalogo completo, cercare un libro, leggere un testo d’assaggio e salvarlo sul Mac per aprirlo con Sonarpad.

- Aggiunta la funzione Meteo, che permette di cercare una città e conoscere la situazione attuale, le temperature, le precipitazioni, il vento e l’umidità, oltre alle previsioni per oggi, domani o un altro giorno.

- Aggiunta la sezione Film al cinema, con i film attualmente nelle sale, le prossime uscite, la trama, la data di uscita e, quando disponibile, il collegamento al trailer.

- Aggiunto un calendario accessibile nel menu Strumenti. È possibile scegliere qualsiasi giorno, consultarne festività, santo e frase del giorno, creare promemoria e aggiungere appuntamenti direttamente al Calendario di macOS.

- Aggiunta la funzione Ricerca percorsi, che permette di calcolare un itinerario a piedi, in bicicletta, in automobile o in sedia a rotelle, scegliendo il percorso più veloce o quello più corto. Sonarpad mostra distanza, durata e indicazioni dettagliate.

- Aggiunta la funzione Converti media, per convertire file audio e video in numerosi formati, tra cui MP3, M4A, M4B, MP4, AVI, MOV, Opus, OGG, FLAC, WAV e AIFF. È inoltre possibile creare un video partendo da un file audio e da un’immagine.

- Aggiunto il Dizionario vocale. È possibile indicare parole o espressioni che la sintesi vocale deve sostituire durante la lettura, così da correggere pronunce errate, abbreviazioni o nomi particolari.

- Aggiunta la ricerca nel vocabolario e nell’enciclopedia Treccani. È possibile cercare una voce, leggerne l’anteprima e importare nell’editor l’intero contenuto oppure soltanto una delle sue sezioni. La funzione è disponibile con l’interfaccia italiana.

- Aggiunta la ricerca accessibile nelle Pagine Bianche e nelle Pagine Gialle. La funzione è disponibile con l’interfaccia italiana.

- Ampliata la sezione Articoli con i pulsanti Articoli recenti e Condividi, per ritrovare rapidamente gli ultimi contenuti letti e condividerli tramite i servizi disponibili su macOS.

- Aggiunte nel menu Articoli le funzioni Aggiungi testata alla comunità di Sonarpad e Testate della comunità di Sonarpad. È possibile proporre un feed RSS o il sito di una testata e importare le fonti condivise dagli altri utenti. Le testate vengono aggiunte e mostrate in base alla Lingua notizie selezionata.

- Migliorata la gestione delle fonti notizie: cambiando la Lingua notizie vengono caricate le fonti predefinite appropriate, senza eliminare le fonti personali aggiunte dall’utente.

- Ampliata la ricerca delle radio con la consultazione per lingua, nazione e città e con i nomi completi e localizzati dei paesi.

- Aggiunta la possibilità di inviare una radio alla comunità Sonarpad, specificandone nome, indirizzo, lingua e genere.

- Aggiunte la registrazione e la programmazione delle radio. Le nuove azioni sono disponibili sia nei risultati della ricerca sia nei preferiti, e le registrazioni vengono salvate direttamente in formato MP3. Dopo aver aperto una radio, è possibile avviare la registrazione anche premendo la lettera R.

- Ampliata la sezione TV con le funzioni Riproduci e registra e Programma registrazione. Le registrazioni programmate utilizzano un LaunchAgent di macOS e possono quindi avviarsi automaticamente anche quando Sonarpad è chiuso. Dopo aver aperto un canale TV, è possibile avviare la registrazione anche premendo la lettera R.

- Migliorata la sicurezza delle registrazioni TV: il flusso viene prima conservato nel formato originale e, al termine, Sonarpad prova a convertirlo automaticamente in MP4. Se la conversione non riesce, la registrazione originale non viene perduta.

- Migliorate la guida TV, l’indicazione del programma ora in onda, il catalogo dei canali e la compatibilità della riproduzione su macOS.

- Aggiunto nel menu File l’elenco dei documenti di testo aperti recentemente, per riaprirli più velocemente.

- Aggiunta la Modalità sola lettura, utile per consultare un documento evitando modifiche accidentali.

- Aggiunto il Sommario del libro per i file EPUB che contengono un indice. È possibile scegliere un capitolo e raggiungerlo direttamente.

- Aggiunta la possibilità di scegliere tra le voci Microsoft ad alta qualità e le voci di sistema di macOS.

- Aggiunta l’opzione per ignorare durante la lettura le pause causate dalle righe vuote.

- Aggiunta nelle impostazioni la possibilità di scegliere di quanti secondi avanzare o tornare indietro durante la riproduzione dei contenuti multimediali.

- Migliorata l’accessibilità delle finestre, dei menu e dei controlli, con una gestione più coerente del focus, del tasto Invio, del tasto Esc e delle scorciatoie da tastiera.

- Migliorata la localizzazione dei messaggi, dei pulsanti e delle finestre di conferma in tutte le lingue supportate.

- Corretto un problema per cui i file multimediali non venivano visualizzati nella finestra video del player.

- Risolti numerosi problemi relativi alla stabilità, alla riproduzione dei contenuti, alle registrazioni programmate, alla gestione delle fonti e alla compilazione su macOS.

- Si ringraziano Leonardo Graziano, Luca Maianti e il gruppo italiano Tecnologia Accessibile per il supporto continuo e il costante beta testing.


Versione 0.2.9 - 1 maggio 2026
- Estese le funzionalità YouTube anche per i Mac Intel e Catalina.
- Velocizzata enormemente la ricerca YouTube.
- Migliore gestione dei risultati YouTube, con canali e playlist inseriti all'inizio.
- Aggiunta la possibilità di aggiungere e rimuovere canali e playlist dai preferiti.
- Aggiunto nelle opzioni il pulsante Anteprima voce.
- Aggiunto in Rimuovi fonti il pulsante Seleziona tutto.
- Aggiunta una barra di progresso per la ricerca da Wikipedia.
- Aggiunto il canale TV Videolina.
- Spostate le voci del menu per le funzionalità aggiuntive in Strumenti, per allineare Sonarpad alla versione per Windows.
- Corretto il comportamento per cui a volte nelle TV non venivano mostrati i programmi ora in onda.
- Aggiunti numerosi canali TV, organizzando la finestra in categorie per una maggiore facilità di consultazione. È stato anche aggiunto un campo di ricerca che mostra i risultati della TV desiderata.

Versione 0.2.8 - 29 aprile 2026
- Aggiunto il menu Strumenti con due nuove voci: Cerca e importa da Wikipedia e Riproduci audio da streaming.
- Cerca e importa da Wikipedia permette di cercare e importare articoli, leggerli e salvarli come audiolibri.
- Riproduci audio da streaming permette di riprodurre contenuti in streaming, ad esempio da YouTube.
- Nella casella di ricerca dello streaming si può digitare qualunque contenuto: il programma lo cercherà e potrà aprire anche canali e playlist.
- La ricerca da YouTube non è abilitata sui Mac Intel per motivi di incompatibilità.
- Si ringrazia per il supporto continuo Leonardo Graziano.
- Per le radio è stato aggiunto un pulsante per andare direttamente alla pagina selezionata nei risultati, senza dover usare ogni volta Vai alla pagina successiva.
- Esteso il segnalibro automatico anche ai file di testo.
- Corretto un problema per cui a volte le audiodescrizioni non venivano salvate per problemi di timeout.
- Aggiunta la possibilità di impostare delle TV preferite.
- Nella lista dei canali TV è stata aggiunta l'indicazione del programma ora in onda.
- Inserita una guida TV completa, consultabile dal giorno precedente fino a cinque giorni dopo la data corrente.

Versione 0.2.7 - 28 aprile 2026
- Migliorato il supporto per i file con diacritici e con codifiche diverse da UTF-8 (incluso il supporto per caratteri cinesi e altre lingue internazionali).
- Corretto il problema per cui la virgola, digitata in un campo di testo, apriva erroneamente le impostazioni.
- Migliorata la rapidità di lettura: ora anche gli articoli lunghi vengono letti più velocemente ed è stata rimossa la pausa dopo i paragrafi.
- Aggiunta la possibilità di aprire con Sonarpad anche file JPG e formati simili, così da poter eseguire l'OCR anche sugli articoli inviati come immagini o fotografie.
- Aggiunta la possibilità di impostare Sonarpad come programma predefinito.
- Da ora Sonarpad può aprire non solo file di testo, ma anche file audio e video, utilizzando il player MPV.
- Aggiunta nelle opzioni la funzione di segnalibro automatico: se si chiude un file, un podcast o un qualsiasi contenuto multimediale, questo verrà riaperto dall'esatta posizione in cui era stato lasciato.
- Da ora le radio non vengono più aperte in Safari, ma vengono riprodotte direttamente tramite il player di Sonarpad.
- Da questa versione l'app è firmata e non richiede più alcuna autorizzazione da parte dell'utente, rendendo l'installazione più semplice.
- Inserito un aggiornamento automatico del programma che controlla, scarica e aggiorna automaticamente Sonarpad.
- Inseriti i moduli aggiuntivi di RaiPlay, Rai Audiodescrizioni, RaiPlay Sound e canali TV. Per utilizzarli sarà necessario richiedere un codice all'autore.
- Per ottenere il codice, seguire la procedura indicata dal programma e inviare la mail generata, assicurandosi che sia effettivamente presente nella posta inviata. Se la procedura viene eseguita correttamente, il codice verrà ricevuto entro circa un minuto.
- Il codice va inserito aprendo le impostazioni con Command + , e spostandosi con VO + freccia destra fino al campo Codice Sonarpad per funzionalità aggiuntive.
- Nota: se aprendo una funzionalità aggiuntiva, ad esempio RaiPlay, compare un errore, significa probabilmente che il codice non è stato copiato integralmente.
- Nei moduli Rai sono state aggiunte la ricerca e la consultazione dei contenuti, che vengono riprodotti tramite il player di Sonarpad.

Versione 0.2.6
- Corretto un bug di wx/macOS per cui all'avvio poteva comparire un errore e sono stati stabilizzati i menu collegati.
- Corretta la scorciatoia Cmd+, per il menu Impostazioni anche quando il focus si trova su editor e controlli.
- Quando si salva un audiolibro il focus viene ora posizionato correttamente sul campo di testo e i nomi file con il punto non vengono più tagliati.
- Aggiunto supporto agli OPML di Lire con divisione in cartelle: le cartelle si aprono come sottomenu e le singole fonti in una finestrella dedicata.
- Il riordino delle fonti articoli gestisce ora il nuovo sistema di cartelle con pulsanti Apri cartella, Cartella principale, Sposta in cartella e Sposta fuori dalle cartelle.

Versione 0.2.5
- Nuove finestre di salvataggio personalizzate per testo e audiolibri su macOS.
- I campi nome file ora accettano correttamente Cmd+V, Cmd+A e gli altri comandi di editing.
- Il programma ricorda ultima cartella e ultimo formato usati per salvataggio testo e audiolibri.
- Aggiunto il salvataggio audiolibri anche in formato M4A e WAV.
- Aggiunto il menu Radio con ricerca per lingua, aggiunta ai preferiti, aggiunta manuale di una stazione e modifica e riordino dei preferiti.
- Migliorata la gestione delle fonti articoli inserite come siti: scoperta del feed dalla pagina e correzione del feed commenti.
- Workflow release macOS aggiornato per includere anche l'artifact Catalina.

Versione 0.2.4
- Miglioramenti importanti all'OCR PDF su macOS con passaggio a pdfium e fallback più robusti.
- Aggiunto export M4B su macOS e affinato il salvataggio testo.
- Migliorata la gestione delle fonti articoli e la protezione del refresh quando una fonte restituisce zero elementi.
- Ottimizzata la sintesi Edge TTS con chunking e retry più affidabili.
- Aggiunta e poi raffinata la pipeline Catalina per build e packaging macOS.

Versione 0.2.2
- Migliorato il caricamento dei PDF su macOS con feedback più chiaro e dialogo finale esplicito.
- Ordinamento alfabetico delle fonti articoli.
- Riparazioni al testo PDF e miglioramenti generali di localizzazione.

Versione 0.2.1
- Stabilizzati shortcut e menu macOS per avvio, pausa, stop e salvataggio.
- Migliorata l'apertura esterna degli episodi podcast su macOS.
- Corretta la persistenza delle impostazioni macOS.
- Rafforzate le workflow di build Intel/macOS e la gestione di Xcode.

Versione 0.2.0
- Prima release macOS di Sonarpad Per Mac.
- Supporto lettura testo, articoli e podcast con sintesi vocale.
- Supporto PDF OCR su macOS, download aggiornamenti e pacchetti DMG dedicati.
- Categorie podcast gerarchiche e primi shortcut globali/macOS.

Seznam změn

Verze 0.5.8 - 15. prosince 2026

1. První nový dokument se jmenuje „Bez názvu“. Číslování dalších dokumentů začíná názvem „Bez názvu 2“. Jakmile všechny nepojmenované dokumenty zavřete nebo uložíte, další se bude opět jmenovat „Bez názvu“.

2. Při ukládání souboru ze SonarMusic nebo SonarTube se nyní automaticky nastaví fokus na tlačítko „Zrušit“, aby bylo snadno dostupné s VoiceOverem. Stahování nebo převod můžete přerušit také klávesou Esc.

3. Pokud je seznam hlasů Microsoft neúplný nebo se ho nepodaří stáhnout, Sonarpad doplní chybějící hlasy z vestavěného seznamu. V nastavení tak znovu najdete i hlas Elsa.

Verze 0.5.7 - 13. prosince 2026

1. Když TMDB označí film nebo seriál jako animovaný, Sonarpad automaticky vyhledá titul na AniListu. Gemini využije ilustrace postav jako pomůcku při jejich rozpoznávání ve scéně. Pokud titul nelze spolehlivě určit nebo chybějí obrázky, tvorba audiopopisu pokračuje jako obvykle.
2. Nabídka Úpravy umožňuje vrátit a zopakovat změnu, vyjmout, kopírovat, vložit a vybrat vše.
3. Nabídka kategorií podcastů a možnosti rychlosti, výšky a hlasitosti řeči používají jazyk rozhraní.
4. V nastavení lze pro ukládání textu zvolit konce řádků Unix (LF, výchozí) nebo Windows (CRLF). Při otevření se rozpoznají také konce řádků systému Windows a klasického Macu.
5. V SonarTube a SonarMusic opět funguje přehrávání a stahování.
6. Nová funkce DailyEmotion má stejné rozhraní jako SonarTube. Můžete vyhledávat videa a kanály, přidávat je do oblíbených a videa přehrávat nebo stahovat.
7. Při vytváření zvukového popisu můžete zadat vlastní pokyny pro Gemini, například „Zaměř se hlavně na oblečení“ nebo „Popiš pohledy, které si postavy vyměňují“. U sportovního přenosu zkuste „Zaměř se hlavně na průběh hry“. Můžete také požádat o jednodušší jazyk nebo méně formální tón. Pokud pole necháte prázdné, zvukový popis se vytvoří jako dosud. Sonarpad si pokyny pamatuje i po opětovném spuštění, a to i tehdy, když okno zavřete bez zahájení tvorby zvukového popisu. Pokyny můžete kdykoli upravit nebo smazat.

Verze 0.5.6 - 16. listopadu 2026

1. Audiopopis s obsazením a fotografiemi z TMDB: zadejte název filmu nebo seriálu a volitelně rok, poté vyberte produkci, řadu a díl. Gemini dostane jména a fotografie herců jako vodítka, nikoli potvrzené identity. Katalogy ukládají odkazy na fotografie pro další použití. U animovaného obsahu nemůže audiopopis tuto službu využívat, protože poskytuje fotografie dabérů, které by nepomohly rozpoznat animované postavy. Zavedení tohoto systému nezaručuje stoprocentní rozpoznání postav, protože TMDB někdy neposkytuje fotografie všech postav z obsazení. Výrazně však zvyšuje spolehlivost rozpoznávání.

2. **Novinka: hlasy Gemini v celém Sonarpadu!** Přirozené a výrazné hlasy blízké lidskému hlasu pro tvorbu audioknih a audiopopisů, čtení zpráv, knih a dokumentů a hlasový výstup ve funkcích programu. Můžete zvolit Sonarpad AI se svým přístupovým kódem nebo osobní klíč Gemini API.

3. Cloudová synchronizace: přidány oblíbené položky SonarMusic mezi Windows, Macem a mobilními zařízeními, včetně skladeb, alb, interpretů a playlistů. Existující seznamy se sloučí a výslovná odstranění se synchronizují.

4. Podcasty: automatické záložky a pozice přehrávání se synchronizují mezi Windows, Macem a mobilními zařízeními, i při přehrávání epizod z mezipaměti Windows. Starší pozice nepřepíšou novější; synchronizuje se také dokončení přehrávání a odstranění záložek.

Verze 0.5.5 - 12. listopadu 2026

Opraveno tlačítko Otevřít při hledání míst a podniků: vybrané místo se nyní otevře v editoru hned napoprvé a kurzor se přesune na začátek. Vylepšena také správa dialogů vyhledávání a výsledků i přecházení mezi stránkami.

Opraveno otevírání cloudové synchronizace z nabídky Soubor: okno synchronizace se nyní vyvolá správně.

Verze 0.5.4 - 11. listopadu 2026

- Přidána cloudová synchronizace mezi Windows, Macem a mobilem pro oblíbená rádia a TV, vlastní zpravodajské zdroje a složky, podcasty a oblíbené položky SonarTube. Propojení dočasným kódem. Oblíbené články se zachovávají tam, kde jsou podporovány. Ruční synchronizace zahrnuje odstranění a diagnostické protokoly. Synchronizují se také kompatibilní předvolby modulů: typ hledání, město počasí a režim střihu. Samostatné ovládání sbírek a předvoleb s limitem 32 KB pro předvolby.

1. SonarTube je nový název přehrávání streamovaného zvuku se stejnými funkcemi. Hledání na YouTube nabízí Vše, Videa, Playlisty, Kanály, Kurzy nebo Podcasty. Volba se ukládá a neovlivňuje přímé odkazy.

2. Rychlejší přepis zvuku a videa na kompatibilních počítačích Mac díky novému enginu optimalizovanému pro CPU. Při nativním spuštění na počítačích Mac s Apple Silicon se používá akcelerace Metal s automatickým návratem k CPU při potížích. Počítače Mac s Intelem a spuštění přes Rosettu používají CPU. Zachován je výběr jazyka a modelu, časové značky, průběh i zrušení. Catalina a systémy starší než macOS 13.3 nadále používají původní engine, který slouží také jako automatická záloha při potížích. Nový engine při prvním použití stáhne vlastní model a při dalších přepisech jej znovu použije.

3. Rozšířen katalog rádií, který je nyní bohatší a úplnější, se stránkováním výsledků a odstraněním duplicit.

4. Přidána funkce střihu mediálních souborů: umožňuje oříznout zvukové a video soubory, poslechnout si náhled střihů, rozdělit soubor na více částí, odstranit nebo obnovit úseky a spojit ponechané části. Video lze také otáčet a přidat zvukovou stopu se samostatným ovládáním hlasitosti původního zvuku a nové stopy a s volitelným opakováním. Vylepšen střih médií: odstraněné části se přeskakují při posunu i náhledu a jsou oznámeny jako odstraněné. Přidána oblast příkazů bez Option nebo Command, nápověda F1, zkratky na tlačítkách a výběr částí s hlasovým oznámením. Časy v hodinách, minutách a sekundách, přímé nastavení střihu a ovládání přidané stopy pouze podle potřeby. Ukládání do více zvukových a video formátů s navrženým názvem a přeloženou příponou názvu; potvrzení před zavřením neuložené práce nebo přerušením exportu. Oříznout multimediální soubor: ukládání a otevírání projektů Sonarpad (.sonarcut) umožňuje pokračovat bez nové komprese souboru. Volitelné klávesy GoldWave ([ začátek, ] konec, Delete odstraní výběr i v pokročilém režimu) a vymazání značek (Option+0 nebo 0 v oblasti příkazů) zachovávají provedené střihy a pozici přehrávání. Nastavení GoldWave a přepsání se pamatuje. Nahrazení originálu vyžaduje potvrzení a vytvoří zálohu; zálohují se i existující cílové soubory.

5. Audiopopis nyní zahrnuje nejnovější vylepšení z Windows: volitelná funkce, ve výchozím stavu vypnutá, umožňuje popis během neverbálních hlasových projevů pouze po ověření umělou inteligencí a nadále chrání dialogy. Přidána výška hlasu a hlasitost filmu, ukládané do projektů, s náhledem mixu při úpravě původní hlasitosti. Vylepšeno pokračování přerušených úloh včetně kompatibilních segmentů: zachovávají se již analyzované části, ověřené hlasové projevy a časové údaje obrazu. Pokud připravené video není kompatibilní, bod obnovení se zachová bez opětovného spuštění od začátku.

6. Do nabídky Nápověda byla přidána volba Odeslat diagnostiku: odešle protokol a hlášení e-mailem vývojáři, včetně jména a nepovinného e-mailu pro odpověď. Protokol již nemusíte ručně hledat ve složce Application Support.

7. Přidáno Spojit multimediální soubory v Nástroje → Multimédia (Option+Shift+Y): spojování zvukových nebo video souborů ve zvoleném pořadí, tlačítka pro přidání, odebrání a změnu pořadí, výběr výstupního formátu, skutečný průběh a zrušení. Videa lze také spojit do jednoho zvukového souboru. Popisky sjednoceny s převodem složky, pole Složka k převodu oddělené od tlačítka výběru a lokalizované potvrzovací dialogy.

8. Přidány Hromadné audioknihy v Nástroje → Čtení a obsah: přidání dokumentů nebo složky, odebrání z fronty, výběr cílové složky a formátů MP3, M4B, M4A a WAV. Používá nastavený hlas a parametry řeči, vytvoří jednu audioknihu pro každý dokument a nabízí podsložky. Existující soubory chrání přidáním čísla k názvu. Skutečný průběh, zrušení, přehled výsledků a pokračování po chybě jednotlivého dokumentu. Využívá mezipaměť a opakované pokusy hlasů Microsoft.

9. Přidána funkce Nahrát podcast v Nástroje → Multimédia: mikrofon, systémový zvuk nebo obojí, výběr mikrofonu, samostatné hlasitosti, pozastavení a pokračování bez vloženého ticha a výstup MP3, M4A nebo WAV. Zahrnuje dobu nahrávání, oznámení VoiceOver, průběh ukládání v procentech a lokalizovaná potvrzení před přerušením práce. Při selhání ukládání se stopy zachovají. Systémový zvuk vyžaduje macOS 13 nebo novější; mikrofon je dostupný i na starších podporovaných verzích včetně Cataliny.

10. Přidána možnost otevřít více dokumentů a přepínat mezi nimi pomocí Command+< (Command+> pro návrat) nebo nabídky Okno. Nabídka Soubor obsahuje Nový dokument a Zavřít dokument. Každý dokument zachovává text, změny a pozici čtení; při ukončení se kontrolují neuložené změny všech dokumentů.

11. Přidán SonarMusic do Multimédií: vyhledávání skladeb, alb, interpretů, playlistů a hudebních videí, návrhy po zadání textu, procházení a stránkování výsledků. Skladby lze přehrát, uložit, přepsat a vytvořit k nim audiopopis pomocí AI se stávajícími multimediálními nástroji.

12. Rychlejší otevírání videí YouTube a skladeb SonarMusic s automatickým použitím dalších metod, pokud první selže.

13. Vylepšen zvukový popis: při zapnutém čtení textu na obrazovce se nyní čtou také závěrečné titulky, které Gemini dokáže rozpoznat.

14. Vylepšeno časování audiopopisu: opraven problém, kdy Gemini po delších úsecích bez prostoru pro komentář mohl nadále popisovat předchozí scény místo aktuální scény.

15. Zvukové popisy: pokud se věta nevejde do dostupné mezery, Sonarpad ji zkusí znovu vytvořit hlasovou syntézou s rychlostí vyšší o 10 %, případně o 15 %, a ověří skutečnou délku. Rychlost se ukládá pouze pro tento popis a zachová se při úpravách, náhledech i dalších exportech; ostatní věty zůstávají beze změny.

16. Audiopopis: minimální požadovaná pauza byla zkrácena na 1,5 sekundy. Sonarpad tak může vytvářet více popisů, a to i v krátkých pauzách, které dříve zůstávaly nevyužité.

17. Audiopopisy: obnovení vět vynechaných kvůli nedostatku místa ověřením skutečné délky syntézy a případným zvýšením rychlosti hlasu o 10 %, nejvýše o 15 %. Již vložené popisy a dialogy zůstávají chráněné; rychlost se v projektu ukládá pro každou obnovenou větu.

18. Přidán kompletní německý překlad Sonarpadu pro macOS: rozhraní, nabídky, kalendář, audiopopisy, zprávy, multimediální nástroje a seznam změn. Němčinu lze vybrat v nastavení.

19. Přidáno hledání míst a firem ve všech jazycích, s mezinárodními výsledky, popisy, hodnocením, počtem recenzí, otevírací dobou a weby, pokud jsou dostupné. V italském rozhraní nahrazuje Bílé a Zlaté stránky a zachovává jejich výsledky i hledání podle jména a telefonního čísla. V ostatních jazycích je dostupné pouze hledání míst a firem.

20. AI audiopopis: přidána volba „Povolit audiopopis během dialogů a komentáře“, která je ve výchozím nastavení vypnutá. Hodí se zejména pro fotbalové zápasy, wrestling a další sportovní přenosy, kde nepřetržitý komentář nechával málo nebo žádný prostor pro popisy Sonarpadu, ale také pro hudební videoklipy. Po zapnutí mohou popisy zaznívat i během řeči nebo zpěvu, aniž by se navzájem překrývaly. Volba se ukládá do projektu pro pozdější úpravy a opětovné generování. Při vypnutí zůstává běžná ochrana dialogů beze změny.

Verze 0.5.2 - 12. října 2026

Hlasy Edge, audiopopisy a spolehlivost

1. Novější připojení Edge. Sonarpad nyní nejprve vyzkouší novou službu Microsoft Edge, která při testování úspěšně vytvořila zvuk. Pokud není dostupná, automaticky použije původní připojení, aniž by změnil zvolený hlas.

2. Méně přerušení. Pokud Edge vrátí chybu HTTP 403, přeruší spojení nebo dočasně odmítne požadavek, Sonarpad se pokusí pokračovat automaticky. Při omezení HTTP 429 počká déle a dodrží dobu určenou Microsoftem. Zastavit nebo Zrušit lze kdykoli.

3. Úplné věty bez začínání od začátku. Sonarpad přijme zvuk až po potvrzení konce (`turn.end`). Prázdný, uříznutý nebo poškozený záznam zahodí a zopakuje pouze danou část. Hotové části audioknihy zůstávají zachovány a audiopopisy dál využívají až osm souběžných syntéz. Zlepšily se také kontroly litevských hlasů, slovníku výslovnosti a delších textů.

4. Srozumitelnější diagnostika. V záznamu je vidět, zda zvuk skutečně vytvořilo nové připojení Edge, nebo starší záložní služba. Samotné navázání spojení se nepovažuje za úspěšnou syntézu.

5. Pohodlnější zkoušení hlasů. Spuštění nové zkoušky hlasu audiopopisu ukončí tu předchozí; zavření nastavení zastaví právě běžící zkoušku. Zlepšilo se i obnovení čtení a ověřování zvuku před přehráváním.

6. Spolehlivější audiopopisy. Sonarpad lépe zpracovává nečekané odpovědi Gemini a neplatné relace. Pokud už generování Sonarpad AI probíhá, počká na výsledek místo spuštění druhého požadavku. Zrušení již nezpůsobuje matoucí chyby.

7. Pomoc s problematickými videi. Pokud časové značky neodpovídají, Sonarpad provede opatrné opravy až tehdy, když běžné zpracování selže. V obtížnějších případech může připravit kopii pro analýzu a zachovat původní zvuk dialogů. Poškozený zvuk lze někdy zachránit pomocí FFmpeg.

8. Další možnost, když se popisy nevejdou. Pokud se žádný popis nevejde do dostupných pauz, Sonarpad může nabídnout další pokus v režimu Stručný. Teprve po samostatném výslovném souhlasu může mluvit přes dialogy a ztlumit původní zvuk. Běžná analýza zůstává beze změny.

Verze 0.5.0 - 22. září 2026

Audiopopis, Nástroje a dávkový převod

1. Do macOS byla přenesena nejnovější vylepšení enginu audiopopisu z verze pro Windows, včetně odolnějšího propojení s Gemini, lepšího zpracování problematických video segmentů a spolehlivějších kontrol během analýzy a opětovného exportu.

2. Ve funkci „Vytvořit audiopopis s AI“ lze nyní zvolit „Použít můj API klíč Gemini“ nebo „Použít Sonarpad AI“. Obě přihlašovací údaje se ukládají odděleně, takže změna režimu nesmaže osobní klíč ani kód Sonarpad AI.

3. Při použití Sonarpad AI se aktuální kredit zobrazuje v poli pouze pro čtení spolu s ovládacími prvky pro zobrazení kódu a vyžádání nového.

4. Pokud soubor obsahuje více zvukových stop, Sonarpad se před vytvořením audiopopisu zeptá, kterou stopu má analyzovat. Vybraná stopa se uloží do projektu a použije se i při dalších operacích.

5. Byla přidána možnost rozpoznávat důležité texty zobrazené na obrazovce a zohlednit je při vytváření popisů.

6. Vytváření audiopopisu může nyní volitelně vytvořit také výsledné video obsahující audiopopis, vedle běžného zvukového výstupu. Zlepšena byla také práce s kontejnery a časovými značkami, pokud je nutný alternativní výstupní formát.

7. Bylo vylepšeno ducking původního zvuku: zeslabení a návrat hlasitosti kolem vyprávění jsou plynulejší, s jemnějším pre-duckem a uvolněním.

8. Do editoru projektu audiopopisu byla přidána funkce „Znovu analyzovat segment“. Pracuje s aktuálně vybraným popisem a automaticky používá naposledy zvolený globální režim AI stejně jako ve Windows.

9. Editor projektu nyní umí uchovat čekající změny několika popisů současně. Koncepty zůstávají zachovány při přechodu mezi segmenty i při vyhledávání; po volbě „Použít“ jsou všechny společně zkontrolovány a použity. Pokud se byť jediný popis nevejde do dostupného ticha, nepoužije se žádná změna a Sonarpad se vrátí k popisu, který je třeba opravit.

10. Opravena cesta pro uložení při vytváření druhého audiopopisu bez zavření okna: po výběru nového zdrojového souboru se nyní vytvoří cesta pro nový soubor místo zachování předchozí.

11. Do nastavení byla přidána volba „Seskupit nabídku Nástroje podle kategorií“. Je-li zapnutá, Nástroje jsou rozděleny na „Čtení a obsah“, „Multimédia“ a „Utility“; po vypnutí se obnoví plochá nabídka.

12. V encyklopedii Treccani byl z přístupného rozhraní odstraněn prázdný ovládací prvek výsledků, který se zobrazoval ještě před vyhledáním. Nyní se zobrazí pouze tehdy, když existují výsledky k výběru.

13. Do Nástroje > Multimédia byla přidána funkce „Převést složku…“. Celou složku lze dávkově převést pomocí stejných formátů a nastavení jako ve funkci „Převést média“, například více souborů WMA do MP3 v jediné operaci.

14. Převod složky zobrazuje průběh po jednotlivých souborech, navrhuje podsložku „Převedeno“, zachovává základní názvy souborů, shrnuje případné chyby a chrání před nechtěným přepsáním a kolizemi cílových názvů.

15. Bylo přidáno nastavení, které je ve výchozím stavu zapnuté a při posunu vpřed nebo vzad v médiích oznamuje jak aktuální pozici, tak celkovou délku v přirozeném formátu, například „1 minuta a 10 sekund z 1 hodiny, 10 minut a 10 sekund“. Po vypnutí Sonarpad nadále oznamuje pouze aktuální pozici stejně jako v předchozích verzích.

16. Během přehrávání klávesová zkratka Option+I kdykoli oznámí pouze celkovou délku média v přirozeném formátu. Zkratka funguje nezávisle na nastavení, které přidává celkovou délku k oznámení při posunu; u živého vysílání Sonarpad oznámí, že jde o živý přenos.

17. Ve funkci Vytvořit audiopopis s AI již motor a hlas nezabírají hlavní okno. Nové tlačítko „Upravit hlas“ otevře samostatné okno s motorem, hlasem, rychlostí a hlasitostí a také s testem hlasu; volby se ukládají pro audiopopis. Pokud toto okno nikdy nepoužijete, rychlost a hlasitost se stejně jako dříve převezmou z obecných nastavení.

18. „Přehrát streamovaná média“ nyní zobrazuje u videa kromě názvu také délku. V „Převést složku“ jsou popisky jasnější: „Vybrat složku k převodu“ a „Cílová složka“; během převodu lze použít „Přerušit převod“, které okamžitě ukončí aktivní proces FFmpeg, odstraní aktuální neúplný soubor a zabrání spuštění dalších souborů.

19. Přidána záložní ochrana pro problematické vícekanálové zdroje (například 5.1, 6.1 nebo 7.1): běžný postup zůstává beze změny a používá se stejně jako dříve; pouze pokud je interní WAV nečitelný, má neočekávaný formát nebo obsahuje neúplné PCM rámce, Sonarpad automaticky znovu vytvoří tento krok jako stereo 48 kHz a pokus zopakuje, aniž by měnil soubory, které již fungují.

20. Po spuštění převodu jednoho souboru nebo celé složky nyní VoiceOver oznámí „Převod zahájen“, takže je ihned zřejmé, že proces začal, bez nutnosti přesouvat se k ukazateli průběhu.

21. Zvýšena spolehlivost zdrojů RSS: pokud původní kanál vydavatele selže nebo nevrátí žádné články, Sonarpad automaticky zkusí kanál Google News omezený na web stejného vydavatele a v jazyce vybraném pro zprávy. Původní RSS zůstává uložené a má přednost; fallback zahrnuje také Il Giornale a běžné technické hostitele kanálů.

22. Opraven problém v macOS, kdy se při zavření upraveného dokumentu a volbě „Neukládat“ mohla výzva k uložení zobrazit podruhé. Sonarpad si nyní potvrzení pro aktuální událost zavření zapamatuje a zeptá se pouze jednou.


23. „Komunitní zdroje“ nyní vždy zobrazují všechny zdroje dostupné pro vybraný jazyk, včetně těch, které již jsou v knihovně. Již importované zdroje jsou označeny „Již importováno“; při jejich výběru se Sonarpad zeptá, zda je chcete nahradit. Nahrazení aktualizuje stejnou položku bez vytvoření duplikátu a zachová složku, do které ji uživatel zařadil.

24. Do Podcastů a RaiPlay Sound byla přidána funkce „Přejít na datum“ podle chování mobilní verze. U podcastů se příkaz zobrazí na začátku podnabídky pouze tehdy, když zdroj obsahuje skutečná data; po výběru data se zobrazí úplný seznam epizod daného dne, včetně epizod mimo prvních 30 položek nabídky. RaiPlay Sound zobrazí kontextové tlačítko „Přejít na datum“, pokud jsou k dispozici položky s datem. Výběry obsahují přímo pouze dostupná data bez nadbytečných popisků pro čistší práci s VoiceOverem.

25. Do přehrávače médií byly přidány klávesové zkratky Home a End: Home nebo Fn + šipka doleva na MacBooku přejde na začátek souboru; End nebo Fn + šipka doprava přejde 5 sekund před konec. Běžné šipky doleva a doprava nadále používají nastavený krok posunu.

Verze 0.4.0 - 3. září 2026

Audiopopis s AI — nová hlavní funkce

- Do nabídky Nástroje byla přímo přidána funkce „Vytvořit audiopopis s AI“. Sonarpad analyzuje zvuk, vyhledá místa bez dialogů, vytvoří popisy pomocí Gemini a použije již dostupné hlasové moduly, aniž by mluvil přes dialogy.

- Byla zlepšena synchronizace mezi děním ve videu a popisy a časy vytvořené Gemini jsou automaticky kontrolovány.

- „Povolit rozšířené pauzy“ je ve výchozím nastavení vypnuto. Lze je zapnout u obsahu s mnoha dialogy nebo malým volným prostorem, aby bylo možné vložit delší popisy.

- Sonarpad se může pokusit rozpoznat postavy a používat jejich jména. Katalogy postav lze zachovat mezi epizodami seriálu pro lepší kontinuitu.

- Projekt lze uložit, později upravit popisy a znovu exportovat bez nutnosti vše znovu generovat pomocí Gemini.

- Pokud je proces přerušen, Sonarpad zachová průběh a umožní v audiopopisu pokračovat. Při vyčerpání kvóty Gemini lze čekat, změnit model nebo práci ukončit bez ztráty již dokončené části.

- V okně lze zvolit jazyk, úroveň podrobnosti, model Gemini, hlasový modul a hlas a použité nastavení se pamatuje. Modul je dostupný v jazycích podporovaných Sonarpadem pro Mac.

- Během generování rozhraní zobrazuje průběh, aktuální stav a Zrušit; po dokončení lze MP3 otevřít přímo v interním přehrávači.

- Zlepšena kompatibilita s videi MKV: Sonarpad spolehlivěji zpracovává nepravidelné nebo chybějící časové značky a, pokud je to možné, přeskočí poškozené pakety bez přerušení audiopopisu.

- Opraven problém, který mohl způsobit selhání závěrečného exportu do MP3 u videí s vícekanálovým zvukem, například Dolby 5.1. Sonarpad nyní automaticky převádí vícekanálový zvuk na stereo, pokud je to nutné pro kódování MP3.

- Pokud video obsahuje více zvukových stop, Sonarpad se před zpracováním zeptá, kterou stopu použít. Přístupný rozbalovací seznam lze měnit šipkami; OK spustí audiopopis s vybranou stopou, zatímco Zrušit zavře okno a vrátí fokus do editoru Sonarpadu.

- Vedle klíče Gemini bylo přidáno zaškrtávací políčko „Zobrazit klíč API“. Klíč je ve výchozím nastavení skrytý a zobrazí se pouze dočasně po zapnutí této volby; po opětovném otevření okna je znovu skrytý.

YouTube a streamování

- Výrazně vylepšeno používání YouTube: vyhledávání a navigace jsou rychlejší a bylo obnoveno správné fungování.

- Volby kvality videa jsou nyní přeložené: místo technické hodnoty „best“ Sonarpad zobrazuje srozumitelný popisek v jazyce rozhraní.

- Sonarpad si pamatuje poslední formát zvolený v Uložit médium. Pokud je například zvoleno MP4, při příštím otevření dialogu zůstane MP4 předvybráno.


Poděkování

- Velké poděkování patří Leonardu Grazianovi a Tizianu Ferrarovi, kteří důkladně testovali funkci Audiopopisu s AI i Sonarpad obecně a významně přispěli k jeho zlepšování.

- Velké poděkování také skupině Tecnologia Accessibile za podporu, testování a podněty.

Verze 0.3.1 - 16. července 2026

- Byl opraven problém, který bránil spuštění Sonarpadu, pokud nabídka Rádio obsahovala oblíbené stanice, kvůli neplatným identifikátorům nabídek wxWidgets.

- Sonarpad je nyní kromě italštiny a angličtiny dostupný také ve francouzštině, španělštině, portugalštině, češtině a polštině.

- Bylo přidáno samostatné nastavení Jazyka zpráv. Toto nastavení je nezávislé na jazyku rozhraní a umožňuje Sonarpadu používat zdroje a služby přizpůsobené vybranému jazyku.

- Byla přidána funkce Počasí, která umožňuje vyhledat město a zjistit aktuální podmínky, teplotu, srážky, vítr a vlhkost, stejně jako předpověď na dnešek, zítřek nebo jiný den.

- Byla přidána sekce Filmy v kinech s aktuálně promítanými filmy, připravovanými premiérami, popisy děje, daty uvedení a, pokud jsou k dispozici, odkazy na upoutávky.

- Do nabídky Nástroje byl přidán přístupný kalendář. Je možné vybrat libovolné datum, zjistit svátky, světce a citát dne, vytvářet připomenutí a přidávat události přímo do Kalendáře macOS.

- Byla přidána funkce Vyhledávání tras, která umožňuje vypočítat pěší, cyklistické, automobilové nebo bezbariérové trasy. Lze zvolit nejrychlejší nebo nejkratší trasu a zobrazit vzdálenost, odhadovanou dobu a podrobné pokyny.

- Byla přidána funkce Převod médií, která podporuje převod zvukových a obrazových souborů do několika formátů, včetně MP3, M4A, M4B, MP4, AVI, MOV, Opus, OGG, FLAC, WAV a AIFF. Je také možné vytvořit video ze zvukového souboru a obrázku.

- Byl přidán Slovník řeči. Je možné určit slova nebo výrazy, které má hlasový syntetizér při čtení nahrazovat, a tím opravit výslovnost, zkratky a specifická jména.

- Sekce Články byla rozšířena o příkazy Nedávné články a Sdílet, které umožňují rychle se vrátit k naposledy čtenému obsahu a sdílet články prostřednictvím služeb dostupných v macOS.

- Do nabídky Články byly přidány položky Přidat zdroj zpráv do komunity Sonarpad a Zdroje zpráv komunity Sonarpad. Je možné odeslat kanál RSS nebo zpravodajský web a importovat zdroje sdílené ostatními uživateli. Zdroje se přidávají a zobrazují podle vybraného Jazyka zpráv.

- Byla vylepšena správa zdrojů zpráv. Změna Jazyka zpráv nyní načte odpovídající výchozí zdroje, aniž by odstranila zdroje přidané samotným uživatelem.

- Vyhledávání rádií bylo rozšířeno o procházení podle jazyka, země a města, včetně úplných a lokalizovaných názvů zemí.

- Byla přidána možnost odeslat rozhlasovou stanici do komunity Sonarpad zadáním jejího názvu, adresy streamu, jazyka a žánru.

- Bylo přidáno nahrávání rádia a plánované nahrávání rádia. Tyto akce jsou dostupné ve výsledcích vyhledávání i v oblíbených a nahrávky se ukládají přímo jako soubory MP3. Po otevření rozhlasové stanice lze nahrávání spustit také stisknutím klávesy R.

- Do nabídky Soubor byl přidán seznam nedávno otevřených textových dokumentů, aby je bylo možné rychleji znovu otevřít.

- Byl přidán režim Pouze pro čtení, který je užitečný pro čtení dokumentu bez rizika nechtěných úprav.

- Byl přidán Obsah knihy pro soubory EPUB, které obsahují obsah. Je možné vybrat kapitolu a přejít přímo na ni.

- Byla přidána možnost volby mezi vysoce kvalitními hlasy Microsoft a systémovými hlasy macOS.

- Byla přidána možnost ignorovat při čtení pauzy způsobené prázdnými řádky.

- Bylo přidáno nastavení pro volbu počtu sekund, o které se má při přehrávání médií posunout vpřed nebo zpět.

- Byla vylepšena přístupnost oken, nabídek a ovládacích prvků, včetně konzistentnější práce s fokusem, klávesami Enter a Escape a klávesovými zkratkami.

- Byla vylepšena lokalizace zpráv, tlačítek a potvrzovacích dialogů ve všech podporovaných jazycích.

- Byl opraven problém, kvůli kterému se multimediální soubory nezobrazovaly v okně videa přehrávače.

- Byla opravena řada problémů ovlivňujících stabilitu, přehrávání médií, plánovaná nahrávání rádia, správu zdrojů a kompilaci v macOS.

- Zvláštní poděkování za trvalou podporu a pravidelné beta testování získávají Leonardo Graziano, Luca Maianti a italská skupina Tecnologia Accessibile.

Verze 0.2.9 - 1. května 2026
- Funkce YouTube byly rozšířeny také na Macy Intel a Catalina.
- Vyhledávání na YouTube bylo výrazně zrychleno.
- Byla vylepšena správa výsledků YouTube, kanály a playlisty se nyní zobrazují na začátku.
- Byla přidána možnost přidávat a odebírat kanály a playlisty z oblíbených.
- V možnostech bylo přidáno tlačítko Náhled hlasu.
- Při odebírání zdrojů bylo přidáno tlačítko Vybrat vše.
- Byl přidán ukazatel průběhu pro vyhledávání ve Wikipedii.
- Byl přidán televizní kanál Videolina.
- Položky nabídky pro doplňkové funkce byly přesunuty do Nástrojů, aby byl Sonarpad sladěn s verzí pro Windows.
- Bylo opraveno chování, kdy se někdy u TV nezobrazovaly právě vysílané pořady.
- Bylo přidáno mnoho televizních kanálů a okno bylo uspořádáno do kategorií pro snazší procházení. Bylo přidáno také vyhledávací pole, které zobrazuje výsledky požadované TV.

Verze 0.2.8 - 29. dubna 2026
- Byla přidána nabídka Nástroje se dvěma novými položkami: Vyhledat a importovat z Wikipedie a Přehrát streamované audio.
- Vyhledat a importovat z Wikipedie umožňuje vyhledávat a importovat články, číst je a ukládat jako audioknihy.
- Přehrát streamované audio umožňuje přehrávat streamovaný obsah, například z YouTube.
- Do vyhledávacího pole streamingu lze zadat jakýkoli obsah: program jej vyhledá a může otevřít také kanály a playlisty.
- Vyhledávání na YouTube není na Macích Intel povoleno z důvodu nekompatibility.
- Zvláštní poděkování patří Leonardu Grazianovi za trvalou podporu.
- U rádií bylo přidáno tlačítko pro přímý přechod na vybranou stránku výsledků, bez nutnosti opakovaně používat Přejít na další stránku.
- Automatická záložka byla rozšířena také na textové soubory.
- Byl opraven problém, kdy se audiopopisy někdy neuložily kvůli časovým limitům.
- Byla přidána možnost nastavit oblíbené TV.
- Do seznamu televizních kanálů byla přidána informace o právě vysílaném pořadu.
- Byl přidán kompletní televizní program, dostupný od předchozího dne až do pěti dnů po aktuálním datu.

Verze 0.2.7 - 28. dubna 2026
- Byla vylepšena podpora souborů s diakritikou a kódováním odlišným od UTF-8, včetně podpory čínských znaků a dalších mezinárodních jazyků.
- Byl opraven problém, kdy čárka zadaná do textového pole chybně otevřela možnosti.
- Byla zlepšena rychlost čtení: dlouhé články se nyní čtou rychleji a pauza po odstavcích byla odstraněna.
- Byla přidána možnost otevírat v Sonarpadu soubory JPG a podobné formáty, aby bylo možné provádět OCR také u článků poslaných jako obrázky nebo fotografie.
- Byla přidána možnost nastavit Sonarpad jako výchozí program.
- Sonarpad nyní může otevírat nejen textové soubory, ale také audio a video soubory pomocí přehrávače MPV.
- V možnostech byla přidána funkce automatické záložky: pokud zavřete soubor, podcast nebo jakýkoli multimediální obsah, bude znovu otevřen přesně v místě, kde jste skončili.
- Rádia se již neotevírají v Safari, ale přehrávají se přímo prostřednictvím přehrávače Sonarpad.
- Od této verze je aplikace podepsaná a již nevyžaduje žádné povolení uživatele, což zjednodušuje instalaci.
- Byla přidána automatická aktualizace programu, která automaticky kontroluje, stahuje a aktualizuje Sonarpad.
- Byly přidány doplňkové moduly RaiPlay, audiopopisy Rai, RaiPlay Sound a televizní kanály. Pro jejich používání je nutné vyžádat si kód od autora.
- Pro získání kódu postupujte podle pokynů programu a odešlete vygenerovaný e-mail; ujistěte se, že je skutečně ve složce odeslané pošty. Pokud je postup proveden správně, kód obdržíte přibližně do jedné minuty.
- Kód se zadává otevřením možností pomocí Command + , a přesunem pomocí VO + šipka doprava na pole Kód Sonarpad pro doplňkové funkce.
- Poznámka: pokud se při otevření doplňkové funkce, například RaiPlay, zobrazí chyba, pravděpodobně to znamená, že kód nebyl zkopírován celý.
- V modulech Rai bylo přidáno vyhledávání a procházení obsahu, který se přehrává pomocí přehrávače Sonarpad.

Verze 0.2.6
- Byla opravena chyba wx/macOS, která mohla při spuštění zobrazit chybu, a byly stabilizovány související nabídky.
- Byla opravena klávesová zkratka Cmd+, pro nabídku Možnosti i tehdy, když je fokus v editoru nebo na ovládacích prvcích.
- Při ukládání audioknihy je nyní fokus správně umístěn do textového pole a názvy souborů s tečkou se již nezkracují.
- Byla přidána podpora OPML z Lire s rozdělením do složek: složky se otevírají jako podnabídky a jednotlivé zdroje v samostatném okně.
- Přeskupování zdrojů článků nyní podporuje nový systém složek s tlačítky Otevřít složku, Hlavní složka, Přesunout do složky a Přesunout ze složek ven.

Verze 0.2.5
- Nová vlastní okna pro ukládání textu a audioknih v macOS.
- Pole názvu souboru nyní správně přijímají Cmd+V, Cmd+A a další editační příkazy.
- Program si pamatuje poslední složku a poslední formát použité pro ukládání textu a audioknih.
- Bylo přidáno ukládání audioknih také ve formátech M4A a WAV.
- Byla přidána nabídka Rádio s vyhledáváním podle jazyka, přidáním do oblíbených, ručním přidáním stanice a úpravou a řazením oblíbených.
- Byla vylepšena správa zdrojů článků přidaných jako weby: vyhledání feedu ze stránky a oprava feedu komentářů.
- Vydávací workflow macOS bylo aktualizováno tak, aby zahrnovalo také artefakt Catalina.

Verze 0.2.4
- Významná vylepšení OCR PDF v macOS díky přechodu na pdfium a robustnějším záložním mechanismům.
- Byl přidán export M4B v macOS a bylo doladěno ukládání textu.
- Byla zlepšena správa zdrojů článků a ochrana obnovování, když zdroj vrátí nula položek.
- Byla optimalizována syntéza Edge TTS pomocí spolehlivějšího dělení na bloky a opakování pokusů.
- Byla přidána a doladěna pipeline Catalina pro sestavení a balení macOS.

Verze 0.2.2
- Bylo vylepšeno načítání PDF v macOS s jasnější zpětnou vazbou a výslovným závěrečným dialogem.
- Abecední řazení zdrojů článků.
- Opravy textu PDF a obecná vylepšení lokalizace.

Verze 0.2.1
- Byly stabilizovány zkratky a nabídky macOS pro spuštění, pauzu, zastavení a uložení.
- Bylo vylepšeno externí otevírání epizod podcastů v macOS.
- Bylo opraveno ukládání nastavení macOS.
- Byla posílena workflow sestavení Intel/macOS a správa Xcode.

Verze 0.2.0
- První macOS verze Sonarpad pro Mac.
- Podpora čtení textu, článků a podcastů se syntézou řeči.
- Podpora OCR PDF v macOS, stahování aktualizací a vyhrazené balíčky DMG.
- Hierarchické kategorie podcastů a první globální/macOS zkratky.

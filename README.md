# Guardiano EU

Applicazione desktop locale che trasforma le regole in domande guidate, controlli chiari e risultati verificabili.

Progetto open source ideato e mantenuto da **Maurizio Cirio / MCProjectLab**.

Pagina ufficiale: https://www.mcprojectlab.com/guardiano-eu.html

## Funzioni

- Controllo guidato AI Act con spiegazione iniziale, tipo di rischio e controlli mancanti.
- Risultato SÌ o NO, con motivo, cosa fare e articolo di riferimento.
- Scadenze locali con giorni rimanenti, obblighi applicabili e termini superati.
- Controllo continuo delle operazioni inviate dai progetti collegati tramite file JSON.
- Decisioni chiare: operazione consentita, da verificare o bloccata.
- Registro locale dei controlli e delle operazioni.
- Report completo esportabile in .txt.
- Registro completo esportabile in .json.
- Struttura predisposta per aggiungere GDPR, NIS2, Cyber Resilience Act e altre normative.

La prima normativa usa il Regolamento (UE) 2024/1689 e segnala anche il calendario dell'Omnibus AI adottato il 29 giugno 2026, distinguendo l'adozione dall'entrata in vigore successiva alla pubblicazione in GUUE. Le fonti ufficiali sono mostrate nell'app come testo, senza collegamenti automatici.

## Privacy e sicurezza

- Nessun account, servizio online o raccolta automatica di dati.
- Nessun browser integrato e nessuna dipendenza da WebView2.
- Nessun collegamento esterno e nessuna porta di rete aperta.
- Dati, cartella inbox e operazioni conservati nella cartella locale dell'applicazione.
- JSON non validi o con campi sconosciuti separati in inbox/rejected.
- Se il controllo delle operazioni incontra un errore, si ferma e segnala il problema.

Guardiano EU è realizzato con Rust e Slint. Il funzionamento normale non richiede Internet.

## Sviluppo

Requisiti: Rust stable e toolchain nativa del sistema operativo.

Comandi:

    cargo fmt --manifest-path src-tauri\Cargo.toml -- --check
    cargo test --manifest-path src-tauri\Cargo.toml
    cargo run --manifest-path src-tauri\Cargo.toml

Build e installer Windows:

    powershell -ExecutionPolicy Bypass -File installer\build-windows.ps1

La compilazione macOS deve essere verificata su un Mac. Firma Developer ID e notarizzazione sono requisiti della futura release macOS stabile.

## Architettura modulare

- src-tauri/ui/app.slint: interfaccia nativa essenziale.
- src-tauri/src/app.rs: collegamento tra UI e motori.
- src-tauri/src/core/models.rs: modelli condivisi.
- src-tauri/src/core/monitor.rs: controlli deterministici sugli eventi.
- src-tauri/src/core/storage.rs: persistenza, inbox ed export locali.
- src-tauri/src/modules/mod.rs: registro dei moduli normativi.
- src-tauri/src/modules/ai_act.rs: domande e classificazione AI Act.

Una nuova normativa viene aggiunta nel registro e in un file dedicato, senza modificare le regole già verificate delle altre normative.

## Stato

Versione 0.1.0. I controlli aiutano a gestire e documentare il sistema. Non sostituiscono certificazioni, decisioni giuridiche o pareri professionali.

## Licenza

Guardiano EU è distribuito con licenza MIT. Consulta il file `LICENSE`.

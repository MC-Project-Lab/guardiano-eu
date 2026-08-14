# Guardiano EU

Applicazione desktop locale per controllare e documentare applicabilità, pratiche vietate, casi ad alto rischio, controlli principali e obblighi di trasparenza dell'AI Act, compreso l'articolo 50.

Versione corrente: **1.00.02** — aggiornata al Regolamento (UE) 2026/1744.

Progetto open source ideato e mantenuto da **Maurizio Cirio / MCProjectLab**.

Pagina ufficiale: https://www.mcprojectlab.com/guardiano-eu.html

## Cosa fa

- guida l'utente attraverso 40 domande su applicabilità, conoscenza dell'AI, pratiche vietate, casi ad alto rischio, controlli principali, ruoli e trasparenza;
- mostra un risultato chiaro, il motivo e le azioni da completare;
- controlla singole operazioni e registra gli esiti;
- esporta report in formato testo, Word e PDF;
- crea un fascicolo locale con report, checklist e spazio per i documenti;
- conserva sul computer controlli, operazioni e scadenze.

## Privacy

- nessun account;
- nessun invio automatico di dati;
- risposte, report e Registro restano sul computer;
- le pagine esterne si aprono nel browser soltanto quando l'utente preme il relativo pulsante.

## Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- Committer e reviewer: Maurizio Cirio / [MC-Project-Lab](https://github.com/MC-Project-Lab).
- Approver delle release: Maurizio Cirio / [MC-Project-Lab](https://github.com/MC-Project-Lab).
- Ogni artefatto firmato deve derivare dal repository pubblico e dalla pipeline GitHub Actions.
- Ogni richiesta di firma richiede l'approvazione esplicita dell'approver.
- Il programma non trasferisce informazioni verso sistemi in rete, salvo un'azione esplicita dell'utente per aprire una pagina esterna.

## Download

La versione Windows è disponibile nella [pagina ufficiale di Guardiano EU](https://www.mcprojectlab.com/guardiano-eu.html).

## Compilazione

Requisiti: Rust stable e toolchain nativa del sistema operativo.

```text
cargo test --manifest-path src-tauri\Cargo.toml
cargo run --manifest-path src-tauri\Cargo.toml
```

Per creare l'installer Windows:

```text
powershell -ExecutionPolicy Bypass -File installer\build-windows.ps1
```

La versione macOS deve essere compilata e verificata su un Mac. La distribuzione stabile richiede firma Developer ID e notarizzazione.

## Limiti

Guardiano EU aiuta a controllare e documentare un sistema. Non sostituisce certificazioni, decisioni delle autorità o pareri professionali.

## Licenza

Distribuito con licenza MIT. Consulta il file `LICENSE`.

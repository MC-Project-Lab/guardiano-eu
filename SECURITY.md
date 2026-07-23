# Sicurezza

## Come funziona

Guardiano EU è un'app nativa realizzata con Rust e Slint. Funziona sul computer, non integra browser, non apre porte di rete e non raccoglie o invia dati automaticamente. I progetti comunicano depositando JSON nella cartella inbox locale.

## Protezioni

- salvataggio sicuro: il file temporaneo viene completato e controllato prima di sostituire quello precedente;
- separazione degli input JSON non validi;
- rifiuto dei campi JSON sconosciuti o scritti nel formato errato;
- se il controllo incontra un errore, si ferma e lo segnala;
- regole fisse e testate: lo stesso insieme di risposte produce lo stesso risultato;
- report completi e verificabili;
- dati limitati al dispositivo.

## Release

Le release pubbliche devono derivare dal repository pubblico, superare i test e includere hash SHA-256 e attestazione di provenienza. Le release stabili richiedono firma Windows; su macOS richiedono Developer ID e notarizzazione.

## Segnalazioni

Le vulnerabilità sfruttabili non devono essere pubblicate in issue aperte. Il canale privato sarà indicato prima della pubblicazione del repository.

## Confini

Attestazione e firma dimostrano provenienza e integrità, non garantiscono da sole l'assenza di vulnerabilità.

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

La firma Windows segue la [Code signing policy](README.md#code-signing-policy). La firma gratuita è fornita da SignPath.io con certificato SignPath Foundation. Ogni artefatto deve provenire dalla pipeline pubblica e ogni richiesta di firma richiede l'approvazione esplicita di Maurizio Cirio.

## Segnalazioni

Le vulnerabilità sfruttabili non devono essere pubblicate in issue aperte. Devono essere segnalate privatamente a `mcprojectlab@proton.me`.

## Confini

Attestazione e firma dimostrano provenienza e integrità, non garantiscono da sole l'assenza di vulnerabilità.

# Guida rapida — Guardiano EU

Guardiano EU affianca le fonti ufficiali dell'Unione europea e aiuta a controllare applicabilità, pratiche vietate, casi ad alto rischio, controlli principali e obblighi di trasparenza, compreso l'articolo 50. Conserva controlli, azioni, report e operazioni nel tempo. Il report indica anche quali prove raccogliere e conservare. I dati restano sul computer.

Il Compliance Checker ufficiale aiuta a comprendere quali regole possono applicarsi. Guardiano EU serve a documentare il controllo e a gestire localmente ciò che deve essere fatto e conservato.

Le 40 domande riguardano le aree indicate nella guida. Il risultato documenta il controllo svolto e non sostituisce una valutazione legale completa o una certificazione.

## Percorso consigliato

1. Controlla il sistema con le 40 domande.
2. Leggi il risultato, correggi ciò che manca e salva il report.
3. Controlla una singola operazione quando devi decidere se procedere.
4. Il Controllo automatico è facoltativo. Serve a controllare operazioni inviate da un altro programma, per esempio un chatbot o un gestionale.
5. Apri il Registro per rivedere ciò che è stato salvato.

## 1. Esegui il Controllo guidato

1. Dalla Home premi **Avvia controllo guidato**.
2. Scegli l'uso previsto del sistema e il tuo ruolo.
3. Premi **Inizia le 40 domande**.
4. Rispondi SÌ quando la frase è vera. Rispondi NO quando non è vera o il controllo richiesto non è presente.
5. Alla domanda 40 premi **Termina, calcola e salva il report**.

I campi obbligatori sono indicati con `*`. Il controllo non parte finché non sono compilati.

Puoi usare **Indietro** per correggere una risposta. Puoi anche aprire la Guida e tornare al Controllo guidato senza perdere il punto raggiunto.

Se le risposte sono contraddittorie, Guardiano EU non salva il controllo e indica quale risposta verificare.

## 2. Leggi il risultato

- **SÌ**: dalle risposte non risultano blocchi.
- **NO**: devi completare le azioni indicate.
- **DA VERIFICARE**: mancano informazioni per concludere.

Il report indica il motivo, le regole applicabili, cosa manca, cosa fare e quali documenti conservare.

Il report documenta il controllo, ma non rende automaticamente il sistema conforme. Per completare il percorso devi eseguire e conservare anche le azioni e le prove indicate.

## 3. Salva il report

Puoi esportare il Controllo guidato in:

- testo: `guardiano-eu-report.txt`;
- Word: `guardiano-eu-report.rtf`;
- PDF: `guardiano-eu-report.pdf`.

Dopo il salvataggio compare **REPORT SALVATO** con il percorso completo. I file vengono creati in `Documenti\Guardiano EU`.

### Crea il fascicolo delle prove

Dopo aver completato il controllo, premi **Crea fascicolo delle prove**. Guardiano EU crea una cartella separata in `Documenti\Guardiano EU\Fascicoli` con:

- il report del controllo;
- la checklist con le voci **MANCANTE**, **DA CONSERVARE** o **DA VERIFICARE**;
- la cartella `Documenti da inserire`.

Premi **Apri fascicolo** e copia nella cartella i documenti effettivi. Guardiano EU non carica i documenti in rete e non li modifica.

Quando si applica l'articolo 50, la checklist indica anche le prove relative all'avviso al primo contatto, agli eventuali richiami nei contesti più rischiosi, agli agenti, alle marcature dei contenuti e al controllo editoriale. Per i testi di interesse pubblico, l'eccezione all'etichettatura richiede una revisione umana sostanziale o un controllo editoriale effettivo insieme alla responsabilità editoriale finale.

## 4. Controlla un'operazione

Questa funzione è manuale e disponibile per tutti.

1. Apri **Controlla operazione**.
2. Inserisci il nome del sistema.
3. In **Cosa fa l'operazione**, seleziona almeno una frase vera. Il campo è obbligatorio.
4. In **Protezioni presenti**, seleziona soltanto le protezioni realmente attive.
5. Premi **Ottieni il risultato**.

Il nome del sistema è obbligatorio ed è indicato con `*`.

Il risultato indica chiaramente:

- **PUOI PROCEDERE**;
- **CONTROLLA PRIMA**;
- **NON PROCEDERE**.

Il report viene esportato separatamente come `guardiano-eu-report-monitoraggio.txt` e non sovrascrive quello del Controllo guidato.

## 5. Controllo automatico — facoltativo

Serve soltanto ai software o servizi configurati per inviare automaticamente le operazioni a Guardiano EU. Esempi: chatbot, sistemi per il personale, credito, istruzione, biometria, contenuti o servizi essenziali.

Per collegare un software o servizio:

1. apri la pagina **Controllo automatico** e copia il percorso della cartella mostrata;
2. consegna il percorso e il formato riportato qui sotto a chi gestisce il software;
3. il software deve salvare in quella cartella un file per ogni operazione da controllare;
4. premi **Attiva controllo automatico**.

Se non utilizzi questo collegamento, lascia il controllo automatico **DISATTIVATO**: il Controllo guidato e il controllo manuale continuano a funzionare normalmente. A ogni apertura di Guardiano EU il controllo automatico parte DISATTIVATO e deve essere attivato volontariamente.

Quando è ATTIVO, Guardiano EU controlla ogni 2,5 secondi la cartella `inbox`:

- i file validi vengono controllati e registrati;
- i file non validi passano in `rejected`;
- il motivo del rifiuto compare nella pagina;
- se il controllo automatico incontra un errore, si disattiva e mostra il motivo.

Il controllo automatico non osserva il computer e non intercetta altri programmi: riceve soltanto i file inviati alla cartella `inbox`.

### Formato per i progetti collegati

```json
{
  "system": "crm-clienti",
  "affectsPerson": true,
  "humanOversight": true,
  "aiInteraction": true,
  "disclosure": true,
  "publicAiContent": false,
  "labelled": false
}
```

## Registro

Il Registro conserva sul computer:

- Controlli guidati;
- operazioni verificate;
- risultati e motivi.

**Registro .json** esporta l'intero storico. **Report .txt** esporta il Controllo guidato più recente.

## Normativa

La pagina Normativa mostra le scadenze e apre le fonti ufficiali nel browser, compresi il Compliance Checker e le Risorse dell'AI Act Service Desk. I link non inviano i dati del controllo.

Guardiano EU usa il Regolamento (UE) 2024/1689 come modificato dal Regolamento (UE) 2026/1744. Le regole comprendono il nuovo divieto applicabile dal 2 dicembre 2026, le scadenze del 2 dicembre 2027 e del 2 agosto 2028 per i sistemi ad alto rischio e la transizione limitata prevista per determinate marcature dei sistemi generativi già esistenti. Quando si applica l'articolo 50, gli obblighi di informazione, marcatura o etichettatura devono essere rispettati e documentati. L'adesione al Code of Practice è volontaria: Guardiano EU la indica come possibilità, senza usarla per decidere il risultato SÌ o NO.

## Feedback

La pagina Feedback apre nel browser il modulo privato MCProjectLab. L'invio è volontario e avviene soltanto quando premi **Invia feedback** nel modulo.

## Versione Aziende

La pagina Versione Aziende presenta soluzioni professionali personalizzate disponibili su richiesta: collegamenti ai software aziendali, lavoro in gruppo, scadenze e promemoria, fascicoli e report aziendali, report personalizzati, altri moduli normativi, configurazione e aggiornamenti. I report personalizzati possono comprendere logo, intestazione, sezioni e formato concordati con l'organizzazione. **Richiedi informazioni** apre un modulo separato nel browser. Guardiano EU rimane aperto: per tornare all'app, selezionala dalla barra delle applicazioni oppure usa `Alt+Tab`. Vengono inviati soltanto l'email, le funzioni selezionate e gli eventuali dettagli inseriti.

## Dati e privacy

- nessun account;
- nessun invio automatico;
- nessuna porta di rete;
- controlli, Registro e report restano sul computer.

## Installazione e disinstallazione

Il setup permette di scegliere la cartella di installazione e se creare il collegamento sul Desktop. Il collegamento nel menu Start viene sempre creato.

La versione 1.00.02 non è firmata digitalmente; Windows può mostrare un avviso SmartScreen.

La disinstallazione elimina il programma, i collegamenti, le impostazioni, il Registro locale, la cartella `inbox` e i report in `Documenti\Guardiano EU`. Prima della conferma viene indicato che la cancellazione è definitiva.

La X di Windows e il pulsante **Esci** chiudono l'applicazione senza cancellare i dati.

Guardiano EU si apre automaticamente con la finestra massimizzata.

## Limite del risultato

Guardiano EU aiuta a controllare e documentare il sistema. Il risultato dipende dalle risposte inserite e non sostituisce le decisioni del responsabile o dell'autorità competente.

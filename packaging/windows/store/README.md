# E-mail per Microsoft Store

La procedura Store compila il client desktop Rust per Windows x64. Richiede Windows 10 build 19041 o successive. La distribuzione e gli aggiornamenti di questa edizione passano da Microsoft Store. Il profilo predefinito è separato da quello della versione autonoma. La migrazione automatica degli archivi della vecchia versione è disattivata.

## Anteprima

Senza le quattro variabili di identità la procedura produce un MSIX PREVIEW con identità provvisoria. Il pacchetto è privo di firma e serve alla verifica tecnica. Non inviarlo a Partner Center e non distribuirlo agli utenti.

## Pacchetto per la certificazione

Riservare il nome in Partner Center e impostare insieme le seguenti variabili di GitHub Actions sul repository. Sono metadati pubblici del pacchetto. Non inserire password o certificati.

| Variabile | Valore |
| --- | --- |
| STORE_NAME | Package/Identity/Name |
| STORE_PUBLISHER | Package/Identity/Publisher completo, incluso CN= |
| STORE_PUBLISHER_DISPLAY | Package/Properties/PublisherDisplayName |
| STORE_DISPLAY | Nome riservato del prodotto |

Eseguire la procedura sul ramo store con un push. Per un aggiornamento incrementare la versione del workspace. Il quarto numero nel manifest MSIX resta zero. La procedura blocca le configurazioni parziali, controlla il contenuto dopo la creazione del pacchetto e usa Defender sull’eseguibile estratto e sul pacchetto. Non pubblica automaticamente.

Estrarre lo ZIP generato da GitHub Actions. Prima della distribuzione verificare il client installato su un ambiente Windows di prova con una firma di sviluppo appropriata e completare i test di certificazione. Caricare il file con suffisso Store.msix in Partner Center. Microsoft firma il pacchetto durante la pubblicazione.

La funzionalità con restrizioni runFullTrust è richiesta perché il client è un programma desktop Win32 nativo con interfaccia egui. Usa le API desktop per il portachiavi di Windows, i file locali della posta, gli allegati e le connessioni ai server degli account. Non richiede privilegi amministrativi.

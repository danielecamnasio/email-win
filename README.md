<p align="center">
  <img src="assets/app-icon/email.png" alt="SamMail" width="100">
</p>

<h1 align="center">SamMail</h1>

<p align="center"><strong>Un client di posta elettronica per Windows, scritto in Rust.</strong><br>
Interfaccia desktop ispirata a Samsung One UI, </p>

<p align="center">
  <a href="https://github.com/danielecamnasio/sammail/actions">Build Windows</a> ·
  <a href="https://github.com/danielecamnasio/sammail/tree/main">Codice sorgente</a> ·
  <a href="https://github.com/danielecamnasio/sammail/issues">Segnalazioni</a>
</p>

## Il progetto

SamMail nasce per offrire un'esperienza di posta desktop semplice, ordinata e coerente. Il progetto utilizza Rust per il motore e-mail e egui/eframe per l'interfaccia. Il restyling One UI è un progetto indipendente, non un prodotto ufficiale Samsung.

L'obiettivo è concentrarsi sulla posta elettronica, senza trasformare il client in una suite di produttività.

## Funzionalità

- Gestione di più account, cartelle e posta unificata.
- Lettura, composizione, risposta, inoltro e allegati.
- Ricerca, filtri, preferiti, bozze, archiviazione e cestino.
- Interfaccia a tre riquadri ridimensionabili, temi chiaro e scuro.
- Sincronizzazione IMAP e invio SMTP; accesso e conservazione locale della posta secondo la configurazione dell'account.
- Modalità portatile per Windows x64.

La disponibilità delle funzioni dipende dal tipo di account e dalla build. I test automatici non sostituiscono le prove con account reali.

## Provider

Il progetto mira a semplificare la configurazione dei principali servizi: Gmail, Yahoo Mail, TIM Mail, Libero Mail, Virgilio Mail, iCloud Mail, Infomaniak e Outlook.

Alcuni provider richiedono password specifiche per le applicazioni o autenticazione OAuth. L'accesso Outlook usa OAuth 2.0; la disponibilità per account aziendali dipende dalle politiche dell'organizzazione. Il riconoscimento del logo non certifica la compatibilità del servizio.

## Download

La prima versione candidata alla distribuzione stabile è **1.0.0**, nel branch `main`. La pubblicazione è subordinata all'esito della build finale.

1. Aprire [GitHub Actions](https://github.com/danielecamnasio/sammail/actions).
2. Selezionare una build Windows x64 riuscita del branch `main`.
3. Scaricare il pacchetto dell'installer nella sezione Artifacts, estrarlo e avviare `E-mail-Setup-x64.exe`.

I pacchetti di sviluppo possono essere firmati con un certificato autofirmato di test, non equivalente a una firma di un editore verificato. Controllare la provenienza del pacchetto e le informazioni di firma prima di eseguirlo. Non è richiesta un'installazione per il pacchetto portatile.

Per provare una casella dimostrativa locale:

```powershell
.\E-mail.exe --sample
```

In modalità portatile, mantenere `portable.txt` accanto all'eseguibile. Dati e impostazioni vengono conservati nella cartella `SamMailData`; le password non vi vengono salvate. Consultare [portable.txt](packaging/windows/portable.txt) per i dettagli.

## Versione 1.0.0

Prima versione con interfaccia One UI, accesso Outlook OAuth 2.0 e installer Windows. `main` è il branch di riferimento; `beta` viene sincronizzato con `main` per questa versione.

## Compilazione

Su Windows, installare Rust (toolchain compatibile con il `rust-version` in Cargo.toml) e i Visual Studio Build Tools con gli strumenti C++ per Windows.

```powershell
git clone https://github.com/danielecamnasio/sammail.git
cd sammail
git switch main
rustup target add x86_64-pc-windows-msvc
.\BUILD-E-mail.ps1
```

L'eseguibile viene generato in `target/x86_64-pc-windows-msvc/release/E-mail.exe`.

| Componente | Percorso |
| --- | --- |
| Applicazione desktop | `apps/sammail` |
| Interfaccia | `crates/ui-egui` |
| Motore e-mail | `crates/engine` |
| Rete e sincronizzazione | `crates/net` |
| Archiviazione locale | `crates/store` |

## Licenza e attribuzioni

MIT oppure Apache 2.0: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
Consultare [ATTRIBUTION.md](ATTRIBUTION.md) per le attribuzioni del codice e dei componenti. I marchi dei provider appartengono ai rispettivi titolari.

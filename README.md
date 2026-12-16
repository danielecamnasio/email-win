<p align="center">
  <img src="assets/app-icon/email.png" alt="SamMail" width="100">
</p>

<h1 align="center">SamMail</h1>

<p align="center"><strong>Un client di posta elettronica per Windows, scritto in Rust.</strong><br>
Interfaccia desktop ispirata a Samsung One UI, in fase di sviluppo.</p>

<p align="center">
  <a href="https://github.com/danielecamnasio/sammail/actions">Build Windows</a> ·
  <a href="https://github.com/danielecamnasio/sammail/tree/beta">Sviluppo One UI</a> ·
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

Alcuni provider richiedono password specifiche per le applicazioni o autenticazione OAuth. L'accesso a Outlook/Microsoft 365 dipende dalla disponibilità della configurazione OAuth nella build; non è garantito nella versione di prova. Il riconoscimento del logo non certifica la compatibilità del servizio.

## Download

La versione di riferimento per i test è **v0.1.1**, branch `beta`. Il restyling v0.2 è stato integrato nel branch `beta`, dove prosegue lo sviluppo.

1. Aprire [GitHub Actions](https://github.com/danielecamnasio/sammail/actions).
2. Selezionare una build Windows x64 riuscita del branch desiderato.
3. Scaricare il pacchetto ZIP nella sezione Artifacts, estrarlo in una cartella e avviare `E-mail.exe`.

I pacchetti di sviluppo possono essere firmati con un certificato autofirmato di test, non equivalente a una firma di un editore verificato. Controllare la provenienza del pacchetto e le informazioni di firma prima di eseguirlo. Non è richiesta un'installazione per il pacchetto portatile.

Per provare una casella dimostrativa locale:

```powershell
.\E-mail.exe --sample
```

In modalità portatile, mantenere `portable.txt` accanto all'eseguibile. Dati e impostazioni vengono conservati nella cartella `SamMailData`; le password non vi vengono salvate. Consultare [portable.txt](packaging/windows/portable.txt) per i dettagli.

## Roadmap

| Versione | Obiettivo | Stato |
| --- | --- | --- |
| v0.1.1 | Base e-mail, compilazione Windows e test di regressione | Build beta riuscita |
| v0.2 | Restyling One UI: design, schermate, icone e loghi provider | In sviluppo |
| v0.3 | Rifiniture e correzioni dell'interfaccia | Pianificata |
| v0.4 | Integrazione dell'installer Windows | Pianificata |

[Roadmap dettagliata One UI](https://github.com/danielecamnasio/sammail/blob/beta/docs/ONE-UI-ROADMAP.md)

Il branch `main` è il riferimento del repository. `beta` è il branch di sviluppo e test attivo, con la nuova grafica integrata. `ui` conserva la cronologia del restyling. Le build di beta non rappresentano ancora una release v0.2 definitiva.

## Compilazione

Su Windows, installare Rust (toolchain compatibile con il `rust-version` in Cargo.toml) e i Visual Studio Build Tools con gli strumenti C++ per Windows.

```powershell
git clone https://github.com/danielecamnasio/sammail.git
cd sammail
git switch beta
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

<p align="center">
  <img src="assets/app-icon/email.png" alt="E-mail" width="100">
</p>

<h1 align="center">E-mail</h1>

<p align="center"><strong>Un client di posta elettronica per Windows, scritto in Rust.</strong></p>

<p align="center">
  <a href="https://github.com/danielecamnasio/email-win/actions">Build Windows</a> ·
  <a href="https://github.com/danielecamnasio/email-win/tree/main">Codice sorgente</a> ·
  <a href="https://github.com/danielecamnasio/email-win/issues">Segnalazioni</a>
</p>

## Il progetto

E-mail nasce per offrire un'esperienza di posta desktop semplice, ordinata e coerente. Il progetto utilizza Rust per il motore e-mail e egui/eframe per l'interfaccia.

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

Scarica la [versione stabile](https://github.com/danielecamnasio/email-win/releases/latest). Per verificare gli aggiornamenti apri **Impostazioni → Informazioni → Verifica aggiornamenti**.

Per provare una build di sviluppo segui questi passaggi.

1. Aprire [GitHub Actions](https://github.com/danielecamnasio/email-win/actions).
2. Selezionare una build Windows x64 riuscita del branch `main`.
3. Scaricare il pacchetto dell'installer nella sezione Artifacts, estrarlo e avviare `E-mail-Setup-x64.exe`.

I pacchetti di sviluppo possono essere firmati con un certificato autofirmato di test, non equivalente a una firma di un editore verificato. Controllare la provenienza del pacchetto e le informazioni di firma prima di eseguirlo. Non è richiesta un'installazione per il pacchetto portatile.

Per provare una casella dimostrativa locale:

```powershell
.\E-mail.exe --sample
```

In modalità portatile, mantenere `portable.txt` accanto all'eseguibile. Dati e impostazioni vengono conservati nella cartella `E-mail`; le password non vi vengono salvate. Consultare [portable.txt](packaging/windows/portable.txt) per i dettagli.

## Dati locali

La versione installata usa `%LOCALAPPDATA%\E-mail` per il profilo e la sottocartella `Dati` per i nuovi archivi. Prima del primo avvio salva una copia di sicurezza. La migrazione degli archivi registrati nella vecchia cartella predefinita rimuove gli originali dopo aver verificato le copie. Se Documenti è sincronizzata con OneDrive, la rimozione può propagarsi al cloud. I percorsi personalizzati restano invariati.

## Compilazione

Su Windows, installare Rust (toolchain compatibile con il `rust-version` in Cargo.toml) e i Visual Studio Build Tools con gli strumenti C++ per Windows.

```powershell
git clone https://github.com/danielecamnasio/email-win.git
cd email-win
git switch main
rustup target add x86_64-pc-windows-msvc
.\BUILD-E-mail.ps1
```

L'eseguibile viene generato in `target/x86_64-pc-windows-msvc/release/E-mail.exe`.

| Componente | Percorso |
| --- | --- |
| Applicazione desktop | `apps/` |
| Interfaccia | `crates/ui-egui` |
| Motore e-mail | `crates/engine` |
| Rete e sincronizzazione | `crates/net` |
| Archiviazione locale | `crates/store` |

## Licenza e attribuzioni

MIT oppure Apache 2.0: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
Consultare [ATTRIBUTION.md](ATTRIBUTION.md) per le attribuzioni del codice e dei componenti. I marchi dei provider appartengono ai rispettivi titolari.

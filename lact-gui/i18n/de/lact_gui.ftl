oc-page = Übertakten
thermals-page = Thermik
software-page = Software Info
lact-gui = LACT GUI
kernel-version = Kernelversion
instance = Instanz
platform-name = Plattformname
api-version = API Version
driver-name = Treibername
driver-version = Treiberversion
compute-units = Compute Units
cl-c-version = OpenCL C Version
local-memory = Lokaler Arbeitsspeicher
features = Funktionalitäten
extensions = Erweiterungen
cache-info = Cache Informationen
nvidia-cache-desc = { $size } L{ $level }
monitoring-section = Überwachung
temperatures = Temperaturen
fan-speed = Lüfterdrehzahl
throttling = Drosselung
auto-page = Automatisch
curve-page = Kurve
acoustic-limit = Akustik Limit (RPM)
acoustic-target = Akustik Ziel (RPM)
min-fan-speed = Minimale Lüfterdrehzahl
zero-rpm = Null RPM
device-not-found = { $kind }-Gerät nicht gefunden
system-section = System
oc-missing-fan-control-warning = Warnung: Unterstützung für Übertaktung ist deaktiviert, Lüftersteuerung ist nicht verfügbar.
amd-cache-desc =
    { $size } L{ $level } { $types } Cache { $shared ->
        [1] lokal pro CU
       *[other] mit { $shared } CUs geteilt
    }
hardware-info = Hardwareinformationen
lact-daemon = LACT Daemon
target-temp = Zieltemperatur (°C)
global-memory = Globaler Arbeitsspeicher
device-name = Gerätename
show-button = Anzeigen
cache-data = Daten
cache-instruction = Instruktions
cache-cpu = CPU
static-page = Statisch
version = Version
info-page = Geräteinformationen
zero-rpm-stop-temp = Zero RPM Stop Temperatur (°C)
static-speed = Konstante Geschwindigkeit (%)
reset-button = Zurücksetzen
pmfw-reset-warning = Warnung: Hierdurch werden die Einstellungen der Lüfter-Firmware zurückgesetzt!
reset-oc-tooltip = Warnung: Die wird alle Takteinstellungen auf Standardwerte zurücksetzen!
amd-oc = AMD Overclocking
amd-oc-status =
    AMD Overclocking ist aktuell: <b>{ $status ->
        [true] Aktiviert
        [false] Deaktiviert
       *[other] Unbekannt
    }</b>
amd-oc-detected-system-config =
    Ermittelte Systemkonfiguration: <b>{ $config ->
        [unsupported] Nicht unterstützt
       *[other] { $config }
    }</b>
disable-amd-oc = AMD Overclocking deaktivieren
enable-amd-oc = AMD Overclocking aktivieren
amd-oc-updating-configuration = Aktualisieren der Konfiguration (die kann etwas dauern)
amd-oc-updating-done = Konfiguration aktualisiert, bitte Systemneustart durchführen, um die Änderungen anzuwenden.
reset-config = Konfiguration zurücksetzen
reset-config-description = Dies wird alle GPU Einstellungen auf ihre Standardwerte zurücksetzen und alle Profile dauerhaft löschen
power-cap = Leistungslimit
watt = W
ghz = GHz
stats-section = Statistiken
gpu-clock = GPU Kern Takt
vram-clock = VRAM Takt
unknown-throttling = Unbekannt
missing-stat = N/A
performance-level-high = Höchster Takt
performance-level-low = Niedrigster Takt
performance-level-manual = Manuell
power-profile-mode = Leistungsprofil Modus
manual-level-needed = Um Energiezustände und -modi nutzen zu können, muss die Leistungsstufe auf „manuell“ eingestellt werden
overclock-section = Takt und Spannung
show-all-pstates = Alle P-Zustände
pstate-list-description = <b>Die folgenden Werte zeigen den Taktraten Versatz für jeden P-State, vom höchsten zum niedrigsten.</b>
no-clocks-data = Keine Informationen zum Takt verfügbar
gpu-clock-offset = Takt Offset
max-gpu-voltage = Maximale Spannung
gpu-voltage-offset = Spannungs-Offset
pstates = Energiezustände
gpu-pstates = GPU Energiezustände
vram-pstates = VRAM Energiezustände
power-usage = Leistungsaufnahme
performance-level-high-description = Immer den höchsten Takt für GPU und VRAM verwenden
performance-level-low-description = Immer den niedrigsten Takt für GPU und VRAM verwenden
performance-level-manual-description = Manuelle Leistungskontrolle
gpu-usage = GPU Auslastung
min-gpu-voltage = Minimale Spannung
performance-level-auto-description = Automatische Anpassung des GPU und VRAM Takts. (Standard)
amd-oc-disabled = AMD Overclocking ist nicht aktiv! <a href="https://github.com/ilya-zlobintsev/LACT/wiki/Overclocking-(AMD)">Einige Funktionen werden nicht verfügbar sein.</a>
disable-amd-oc-description = Dies wird die AMD Overclocking Unterstützung (Overdrive) beim nächsten System-Neustart deaktivieren.
amd-oc-description =
    { $config ->
        [rpm-ostree] Diese Option aktiviert/deaktiviert die AMD Overdrive Unterstützung durch Setzen von Boot-Flags mittels <b>rpm-ostree</b>.
        [unsupported]
            Das aktuelle System wird für die automatische Overdrive-Konfiguration nicht als unterstützt erkannt.
            Sie können versuchen, Overclocking manuell in LACT zu aktivieren, aber dies könnte eine manuelle Neuerstellung des initramfs erfordern, um aktiv zu werden.
            Falls dies nicht funktioniert, kann als Rückfalllösung der Bootparameter <b>amdgpu.ppfeaturemask=0xffffffff</b> im Bootloader hinzugefügt werden.
       *[other] Diese Option aktiviert/deaktiviert die AMD Overdrive Unterstützung, indem die Datei <b>{ $path }</b> erstellt und das initramfs aktualisiert wird.
    }

    Weitere Informationen <a href="https://github.com/ilya-zlobintsev/LACT/wiki/Overclocking-(AMD)">im Wiki</a>.
gpu-clock-avg = GPU Kern Takt (Durchschnitt)
enable-amd-oc-description = Dies wird die Overdrive Funktionen des amdgpu Treibers aktivieren, indem die Datei <b>{ $path }</b> erstellt und das initramfs aktualisiert wird. Sind Sie sicher, dass Sie dies tun wollen?
gpu-clock-target = GPU Kern Takt (Ziel)
gpu-voltage = GPU Spannung
gpu-temp = Temperatur
no-throttling = Nein
performance-level-auto = Automatisch
add-profile = Neues Profil hinzufügen
import-profile = Profil aus Datei importieren
auto-switch-profiles = Automatisch umschalten
all-rules-matched = Alle der folgenden Regeln treffen zu:
any-rules-matched = Jeder der folgenden Regeln trifft zu:
profile-activation-desc = Aktiviere Profil '{ $name }' wenn:
enable-pstate-config = P-State-Konfiguration
create-profile = Profil erstellen
profile-copy-from = Einstellungen übernehmen von:
create = Erstellen
delete-profile = Profil löschen
edit-rules = Regeln bearbeiten
remove-rule = Regel löschen
profile-rules = Profilregeln
export-to-file = In Datei exportieren
profile-activation = Aktivierung
profile-hooks = Hooks
rename-profile = Profil umbenennen
pstates-manual-needed = Um die P-State Konfiguration ändern zu können, muss die Leistungsstufe auf „manuell“ eingestellt werden
edit-rule = Regel bearbeiten
rename-profile-from = Umbenennen des Profils <b>{ $old_name }</b> in:
activation-settings-status =
    Die ausgewählten Aktivierungseinstellungen <b>{ $matched ->
        [true] treffen zu
       *[false] treffen nicht zu
    }</b>
name = Name
cancel = Abbrechen
default-profile = Standard
save = Speichern
settings-profile = Einstellungsprofil
profile-rule-process-name = Prozessname:
mhz = MHz
profile-hook-command = Einen Befehl ausführen, wenn das Profil { $cmd } ist:
profile-hook-activated = Aktiviert:
profile-hook-deactivated = Deaktiviert:
profile-rule-process-tab = Ein Prozess läuft gerade
profile-rule-gamemode-tab = Gamemode ist aktiv
profile-rule-args-contain = Argumente enthalten:
profile-rule-specific-process = Mit einem spezifischen Prozess:
activation-auto-switching-disabled = Der automatische Profilwechsel ist momentan deaktiviert
profile-hook-note = Hinweis: Diese Befehle werden als root durch den LACT Daemon ausgeführt und haben keinen Zugriff auf die Desktopumgebung. Somit können sie keine grafischen Anwendungen starten.
mebibyte = MiB
reconnecting-to-daemon = Verbindung zum Dienst verloren, verbinde neu...
daemon-connection-lost = Verbindung verloren
plot-show-detailed-info = Genaue Informationen anzeigen
workgroup-size = Arbeitsgruppengröße
temperature-sensor = Temperatursensor
vram-usage = VRAM Nutzung:
hw-ip-info = Hardware IP Information
hw-queues = Warteschlangen
speed-change-threshold = Schwellwert für Drehzahländerung
automatic-mode-threshold = Automatikmodus Schwellwert (°C)
automatic-mode-threshold-tooltip =
    Schalte Lüftersteuerung in Automatikmodus, wenn die Temperatur unter diesem Wert ist.

    Viele Nvidia GPUs unterstützen das Stoppen des Lüfters nur im Automatikmodus der Lüftersteuerung, während benutzerdefinierte Lüfterkurven einen begrenzten Drehzahlbereich wie zum Beispiel 30-100% haben.

    Diese Option erlaubt das Umgehen dieser Einschränkung durch Nutzung der benutzerdefinierten Lüfterkurve nur oberhalb einer spezifischen Temperatur, während der in der Karte eingebaute Automatikmodus, der null Umdrehungen unterstützt, unterhalb dieser Temperatur genutzt wird.
spindown-delay-tooltip = Wie lange die GPU bei einem niedrigeren Temperaturwert sein muss, bevor der Lüfter gedrosselt wird
apply-button = Anwenden
revert-button = Rückgängig
bytes = Bytes
kibibyte = KiB
gibibyte = GiB
performance-level = Leistungsstufe
generate-debug-snapshot = Erzeuge Debug Abbild
dump-vbios = Dump VBIOS
reset-all-config = Komplette Konfiguration zurücksetzen
stats-update-interval = Aktualisierungsintervall (ms)
historical-data-title = Historische Daten
graphs-per-row = Graphen pro Reihe:
time-period-seconds = Zeitperiode (Sekunden):
reset-all-graphs-tooltip = Setzt alle Graphen auf Standard
add-graph = Graph hinzufügen
delete-graph = Graph löschen
edit-graphs = Bearbeiten
export-csv = Als CSV exportieren
edit-graph-sensors = Graph Sensoren editieren
theme = Thema
theme-auto = Automatisch
crash-page-title = Anwendung abgestürzt
exit = Verlassen
spindown-delay = Drosselungsverzögerung (ms)
vf-curve-editor = VF Kurven Editor
nvidia-vf-curve-warning =
    Der Spannungs-Frequenzkurveneditor beruht auf undokumentierten Treiberfunktionalitäten.
    <span weight="heavy" underline="single">Benutzung auf eigene Gefahr</span>.
voltage = Spannung
frequency = Frequenz
vf-active-curve = Aktive Kurve
vf-base-curve = Basiskurve
vf-curve-visible-range = Sichtbare Spanne (%):
vf-curve-visible-range-to = bis
vf-curve-flatten-right = Kurve nach rechts abflachen
preferences = Einstellungen
ui = Benutzeroberfläche
daemon = Daemon
about = Über
close = Schließen
confirm = Bestätigen
confirm-settings = Einstellungen bestätigen
settings-confirmation = Wollen Sie die Einstellungen behalten? (Rücksetzung in { $seconds_left } Sekunden)
error-heading = Fehler
daemon-info-heading = Daemon Info
version-mismatch-description =
    Versionsunterschied zwischen GUI und Daemon ({ $gui_version }-{ $gui_commit } vs { $daemon_version }-{ $daemon_commit })!
    Wenn Sie LACT aktualisiert haben, müssen Sie den Dienst neu starten.
menu = Menü
displays-page = Anzeigeinformationen
display-title = Anzeige { $identifier }
display-manufacturer = Hersteller
display-product-code = Produkt Code
display-model = Modell
display-physical-size = Physische Größe
display-connection = Verbindung
display-manufacture-date = Herstellungsdatum
gui-version = GUI Version
gtt-usage = GTT Nutzung:
power-mizer-mode-adaptive = Adaptiv
power-mizer-mode-prefer-maximum-performance = Bevorzuge maximale Leistung
power-mizer-mode-prefer-consistent-performance = Bevorzuge konsistente Leistung
power-mizer-mode-auto-description = Den Treiber die Leistungsrichtlinie wählen lassen.
power-mizer-mode-adaptive-description = GPU Takt basierend auf GPU Nutzung anpassen.
power-mizer-mode-prefer-maximum-performance-description = Bevorzuge maximale Leistung innerhalb der Treiberlimits.
power-mizer-mode-prefer-consistent-performance-description = Sperre auf GPU Basistakte.
vf-curve-flatten-selection = Auswahl abflachen
service-explanation =
    Das Anwenden der GPU Einstellungen erfordert den LACT Systemdienst.
    Ohne den Systemdienst läuft LACT nur im Standalone Modus, in welchem nur Informationen und Überwachung verfügbar sind.
service-connection-status = Verbindungsstatus
service-status = Dienststatus
service-permission-denied =
    Zugriff verweigert, der Dienst ist nicht konfiguriert, um Verbindungen von Ihrem Benutzer zu erlauben.
    Siehe <a href="https://github.com/ilya-zlobintsev/lact#configuration">GitHub</a> für mehr Informationen
service-connected = verbunden
service-disconnected = nicht verbunden
service-version = Dienstversion
service-version-mismatch = abweichend
service-logs = Dienstprotokolle
service-start = Starten
service-stop = Stoppen
service-restart = Neustarten
displays-missing = Keine Anzeigen erkannt
color-scheme = Farbschema
color-scheme-auto = System
color-scheme-light = Hell
color-scheme-dark = Dunkel
power-mizer-mode = PowerMizer Modus
power-mizer-mode-auto = Auto
gpu-voltage-boost = Spannungsanhebung
gpu-voltage-boost-tooltip = Steuert, wie viel des vom Treiber festgelegten zusätzlichen Spannungsspielraums verfügbar ist. 100% bedeutet den kompletten Spielraum, nicht 100% der kompletten GPU-Spannung. Mehr Spielraum kann höhere Taktraten stützen, aber Leistungsaufnahme und Hitze erhöhen.
setup-error = Setup Fehler: { $error }
no-fan-detected = Kein Lüfter erkannt
no-sensors-found = Keine Sensoren gefunden
reset-now-button = Jetzt zurücksetzen
default-button = Standard
service-setup-title = Diensteinrichtung
service-autostart = Autostart beim Hochfahren
service-autostart-disable = Autostart auch deaktivieren
extra-clocks = Extra Takte
enable-locked-clocks = Gesperrte Takte
performance-level-profile-min-sclk = Profiling: Niedrigster GPU-Takt
performance-level-profile-standard = Profiling: Standard
enable-vf-curve = Benutzerdefinierte VF Kurve
performance-level-profile-peak = Profiling: Spitzentakt
performance-level-profile-min-mclk = Profiling: Niedrigster VRAM-Takt
power-section = Leistung
performance-level-profile-standard-description = Fester Profiling-Modus
vf-curve-editing-disabled = Bearbeiten der VF-Kurve ist auf der OC Seite deaktiviert
core-section = Kern
advanced-features = Erweiterte Funktionen
max-clock = Maximaler Takt
pstate-clock-offset = P-State { $pstate } Takt Offset
pstate-clock-voltage = P-Zustand { $pstate } Spannung
min-clock = Minimaler Takt
pstate-clock = P-Zustand { $pstate } Takt
vram-section = VRAM
performance-level-profile-min-mclk-description = Zwingt den VRAM-Takt auf die niedrigste Stufe
performance-level-profile-min-sclk-description = Zwingt den GPU-Takt auf die niedrigste Stufe
performance-level-profile-peak-description = Zwingt die GPU- und VRAM-Takte auf die höchsten Stufen
language = Sprache
language-system-default = Systemstandard
language-restart-notice = LACT GUI neu starten, um die Sprachänderung anzuwenden.
detach-page = { $page } ablösen
page-detached = Diese Seite ist in einem anderen Fenster geöffnet.
show-page-window = Fenster fokussieren
reattach-page = Zum Hauptfenster zurückkehren
mv = mV
nvidia-pstate-offsets-description = Zeige Offsets für Nicht-P0-Zustände. Standardmäßig deaktiviert, da keine bekannte Geräte/Treiber Version diese unterstützt.
experimental-features = Experimentelle Funktionen
nvidia-pstate-offsets = NVIDIA pro-P-Status Offsets
pstate = Energiezustand
uma-carveout = UMA Ausschnittgröße
uma-carveout-caption = Menge des für dediziertes VRAM reservierten Speichers. Benötigt Neustart, um aktiv zu werden.
pcie-speed = PCIe-Geschwindigkeit
process-monitor-page = Prozessmonitor
fan-mode = Lüftermodus
fan-curve-editor = Lüfterkurven-Editor
clock-domains-section = Taktdomänen
xbar-clock-offset = XBAR-Takt-Offset
sys-clock-offset = SYS-Takt-Offset
xbar-voltage-offset = XBAR-Spannungs-Offset
sys-voltage-offset = SYS-Spannungs-Offset
nvidia-clock-domains = Zusätzliche NVIDIA-Taktdomänen
nvidia-clock-domains-description = Erlaubt das Übertakten über XBAR-/SYS-/MSVDD-Offsets. Nur auf wenig Hardware getestet und nutzt eine undokumentierte ABI.

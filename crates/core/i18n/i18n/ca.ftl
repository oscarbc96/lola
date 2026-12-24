time-just-now = ara mateix
time-minutes-ago =
    { $count ->
        [one] fa { $count } minut
       *[other] fa { $count } minuts
    }
time-hours-ago =
    { $count ->
        [one] fa { $count } hora
       *[other] fa { $count } hores
    }
time-days-ago =
    { $count ->
        [one] fa { $count } dia
       *[other] fa { $count } dies
    }
money = { $amount } €
table-free = Lliure
table-busy = Ocupada
table-draft = A mitges
table-ready = Per portar
table-sending = Enviant
table-unsent = No enviada
banner-offline = Sense wifi. Continua: tot s'enviarà sol quan torni.
banner-wrong-server = Aquest no és el servidor vinculat.
banner-unlinked = Administració ha desvinculat aquest aparell.
banner-kitchen = Cuina no està connectada: avisa-la de paraula.
banner-bar = La barra no està connectada: avisa-la de paraula.
tables-title = Taules
table-title = Taula { $name }
zone-inside = Interior
zone-terrace = Terrassa
zone-bar = Barra
zone-free =
    { $count ->
        [one] { $count } lliure
       *[other] { $count } lliures
    }
section-now = Ara
course-first = Primer
course-starters = Entrants
course-mains = Segons
course-extra = Extra
course-desserts = Postres
table-empty = Sense comandes.
order-unsent = Comanda no enviada. Cuina encara no la veu. S'enviarà sola quan torni el wifi.
back = Enrere
undo = Desfer
loading = Carregant…
pair-address = Adreça del servidor
pair-code = Codi
pair-bad-code = El codi no és vàlid.
pair-wrong-server = És un altre servidor.
pair-unreachable = No hi ha cap servidor en aquesta adreça.
pair-refused = El servidor no ha acceptat el codi.
pair-failed = No s'ha pogut vincular.
error-offline = La connexió s'ha tallat abans de la resposta.
error-unsupported-version = L'aplicació i el servidor tenen versions que no van juntes.
error-bad-frame = El servidor no ha entès la petició.
error-not-authenticated = El dispositiu encara no s'ha identificat. Torna-ho a provar.
error-bad-credentials = El servidor no reconeix aquest dispositiu.
error-bad-pairing-code = El codi no és vàlid.
error-unlinked = Administració ha desvinculat aquest dispositiu.
error-wrong-pin = PIN incorrecte.
error-no-pin = Encara no hi ha cap PIN.
error-invalid-pin = Un PIN té de 4 a 8 xifres.
error-too-many-attempts = Massa PIN incorrectes. Espera uns minuts.
error-no-shift = Primer comença el torn.
error-no-admin-session = Torna a escriure el PIN d'administració.
error-forbidden = Aquest dispositiu no pot fer això.
error-storage-full = El servidor no ho ha pogut desar: no s'ha fet.
error-internal = El servidor ha tingut un problema.
pair-no-address = Escriu l'adreça del servidor.
pair-code-expired = El codi no és vàlid o ha caducat. Demana'n un altre.
scan-title = Vincula aquest dispositiu
scan-help = Escaneja el QR d'Administració. Connecta el wifi i ho configura tot. Si Android pregunta pel wifi, accepta.
scan-camera = Per escanejar cal la càmera. Dona-li permís o escriu el codi.
scan-type = Escriure el codi
code-title = Escriu el codi
code-help = Connecta't abans al wifi del local. L'adreça i el codi surten sota el QR.
key-erase = Esborra
setup-title = Configurant
setup-ready = Tot a punt
setup-wifi = Wifi
setup-own-wifi = El que ja té el dispositiu
setup-server = Servidor
setup-server-detail = El del local
setup-data = Dades
setup-data-detail = Carta, menú i taules
setup-role = Rol
setup-start = Començar
permission-title = Cal permís per a la xarxa local
permission-help = Lola parla amb el servidor del local pel wifi, sense internet. Android ho anomena «dispositius propers». Sense aquest permís no pot enviar comandes.
permission-button = Donar permís
permission-denied = Sense el permís no es pot connectar. Si Android ja no pregunta, dona'l a Configuració.
permission-revoked = El permís s'ha retirat i Lola ha perdut el servidor. Torna'l a donar.
permission-settings = Obrir Configuració
permission-later = Continuar sense connexió
wifi-help = Android et preguntarà si vols desar el wifi del local. Accepta.
wifi-join = Connectar el wifi
wifi-typed-help = Obre el wifi, tria aquesta xarxa i escriu la contrasenya. Després torna aquí.
wifi-password = Contrasenya
wifi-open = Obrir el wifi
wifi-joined = Ja hi estic connectat
wifi-refused = Sense el wifi del local no es pot vincular. Torna-ho a provar i accepta.
wifi-failed = Android no ha pogut desar el wifi. Connecta-t'hi des de Configuració i torna.
role-title = Canviar de rol
role-help = Connectat a { $address } pel wifi del local. Toca un rol i s'obre la seva pantalla.
role-waiter = Cambrer
role-waiter-detail = Taules, comandes i cobrar
role-kitchen = Cuina
role-kitchen-detail = Plats per preparar
role-bar = Barra
role-bar-detail = Begudes i taules per cobrar
role-admin = Administració
role-admin-detail = Carta, menú, equip i aparells
role-now = Ara
role-with-pin = Amb PIN
admin-pin-title = PIN d'encarregat
admin-pin-help = Cal per obrir Administració.
pin-enter = Entrar
who-title = Qui ets?
who-change-role = Canviar de rol
who-change = Canviar de cambrer
who-empty = Encara no hi ha ningú a l'equip. Afegeix-lo des d'Administració.
who-pin = El teu PIN
link-title = Vincular dispositiu
link-role = Què farà el dispositiu nou
link-help = Obre Lola al dispositiu nou i escaneja. Es connecta al wifi i queda configurat sol.
link-no-camera = Sense càmera
link-warning = El codi val 10 minuts i un sol dispositiu. El QR porta la contrasenya del wifi: ensenya'l només al teu equip.
link-new = Codi nou
refused-offline = Cal connexió amb el servidor. Torna-ho a provar quan torni el wifi.
refused-queue = Encara hi ha coses per enviar. Espera que surtin.
refused-other = Ara no es pot fer.
shift-channel = Torn en marxa
shift-on = Torn de { $name }
ready-title = Per portar
ready-line = { $name }, taula { $table }
update-notice = Hi ha una versió nova
update-install = Actualitza
update-downloading = Descarregant…
update-failed = No s'ha pogut descarregar. Torna-ho a provar.
update-storage = No s'ha pogut desar. Allibera espai al telèfon.
update-permission = Per actualitzar, Android ha de deixar que Lola instal·li apps. Activa-ho als ajustos i torna: Android et demanarà confirmar.
update-permission-open = Obre els ajustos
update-later = Ara no

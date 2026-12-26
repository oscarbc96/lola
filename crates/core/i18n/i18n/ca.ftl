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
banner-refused = Taula { $name }: la comanda s'ha refusat. No s'ha enviat, revisa-la.
banner-allergies-refused = Taula { $name }: el canvi d'al·lèrgies s'ha refusat. Es mantenen en aquest mòbil: revisa-les.
banner-move-refused = Taula { $name }: no s'ha pogut canviar a la taula { $to }. Continua a la { $name }.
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
section-now = Begudes
course-first = Primer de tot
course-starters = Primers
course-mains = Segons
course-extra = Torn extra
course-desserts = Postres
table-empty = Sense comandes.
order-unsent = Comanda no enviada. Cuina encara no la veu. S'enviarà sola quan torni el wifi.
back = Enrere
undo = Desfer
app-loading = Carregant…
start-failed = Lola no s'ha pogut obrir. Tanca-la i torna-la a obrir.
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
send = Enviar
review = Revisar
review-count = Revisar { $count }
review-title = Revisar taula { $name }
review-add = Afegir més articles
add = Afegir
add-priced = Afegir { $price }
remove-one = Treure'n un
add-one = Afegir-ne un
close = Tancar
save = Desar
done = Fet
next = Següent
menu-tab = Menú
notes = Notes
missing-choice = Falta triar: { $name }
without = Sense { $name }
remove-hint = Porta (toca per treure)
hint-choose = tria
hint-options = opcions
sold-out = Esgotat
available-again = Torna a haver-n'hi
left = En queden { $count }
search = Buscar
search-hint = Dues lletres i prou
search-empty = No s'ha trobat res
special = Comanda especial
special-what = Què volen?
special-price = Preu (€), o es demana en cobrar
special-bad-price = Aquest preu no és vàlid.
station-kitchen = Cuina
station-bar = Barra
allergies = Al·lèrgies
allergies-title = Al·lèrgies, taula { $name }
allergies-bar = Al·lèrgia: { $names }
allergies-change = Canviar
allergies-none = Cap al·lèrgia
allergies-note = Qui o què més
allergies-note-hint = Ex.: menú 2, molt greu
allergens-contains = Al·lèrgens
allergens-none = Al·lèrgens: cap
allergens-option = Segons l'opció
clash-traces = Traces
clash-unknown = Falten al·lèrgens
station-summary =
    { $count ->
        [one] { $count } comanda per preparar, la més antiga primer
       *[other] { $count } comandes per preparar, la més antiga primer
    }
station-minutes = { $count } min
station-who-terrace = { $name }, terrassa
station-taken-at = Presa a les { $time }
station-now = Ara: { $course }
station-later = Després: { $course }. No preparis
station-later-mixed = Després. No preparis
station-now-mixed = Ara
station-preparing = Preparant
station-ready = Llest
station-finish = Tot preparat
station-ready-title = Preparat, pendent de portar
station-waiting-title = Esperen el Marxa del cambrer
station-not-yet = Encara no està
station-just-now = Ara
station-seen = Vist
station-marched =
    { $course ->
        [first] Marxa el primer de tot
        [starters] Marxen els primers
        [mains] Marxen els segons
        [desserts] Marxen les postres
       *[extra] Marxa l'extra
    }
station-cancelled-banner = Plat anul·lat
station-seen-cancelled = Vist, anul·lat
bar-no-table = Falta la taula de la barra. L'ha d'afegir l'administració.
station-contains = Conté { $names }
station-traces =
    { ELIDES($names) ->
        [yes] Traces d'{ $names }
       *[no] Traces de { $names }
    }
station-options = Segons l'opció: { $names }
station-unreviewed = Al·lèrgens sense revisar
station-removed = Sense { $name }
station-moved =
    { $table }: { $name } passa { $from ->
        [extra] d'extra
       *[other] de { $from }
    } a { $to }
station-changed = { $table }: { $name } canvia de grup
station-cancelled = { $table }: anul·lat, { $name }
station-undone = { $table }: torna a esperar, { $name }
station-allergies = { $table }: al·lèrgia afegida, { $names }
station-allergy-note = { $table }: nota d'al·lèrgia, { $note }
station-allergy-note-gone = { $table }: sense nota d'al·lèrgia
station-merged = { $table }: comandes ajuntades
station-skipped = { $table }: hi ha línies que no han entrat
allergen-gluten = Gluten
allergen-crustaceans = Crustacis
allergen-eggs = Ous
allergen-fish = Peix
allergen-peanuts = Cacauets
allergen-soybeans = Soja
allergen-milk = Llet
allergen-nuts = Fruits secs
allergen-celery = Api
allergen-mustard = Mostassa
allergen-sesame = Sèsam
allergen-sulphites = Sulfits
allergen-lupin = Tramussos
allergen-molluscs = Mol·luscs
menu-diner = Persona { $number }
menu-diner-add = Una persona més
menu-same = Igual que el { $number }
menu-choose = Tria els plats
menu-half = Mig menú
menu-full = Menú
menu-starter = Primers
menu-main = Segons
menu-dessert = Postres
menu-drink = Beguda
repeat-round = Repetir ronda
edit-round = Editar
move-table = Canviar de taula
move-to = Taula { $name }
move-none = No hi ha cap taula lliure.
pending-title = Pendents de cobrar
pending-preparing = Preparant begudes
pending-serve = Begudes per portar
pending-part = Falta una part
pending-served = Tot preparat
pending-bill = { $table }. Total { $total }, ja pagat { $paid }
pending-charge = Cobrat { $amount }, tancar
pending-unserved = Encara hi ha coses per portar. Tancar igualment?
pending-unpriced = Falta un preu: cal posar-lo abans de cobrar.
pending-offline = Sense connexió no es pot cobrar.
pending-undo = Desfer: { $table } cobrada
bar-order = Comanda per a la barra
bar-send = Enviar
sold-out-button =
    { $count ->
        [0] Esgotat
       *[other] Esgotat ({ $count })
    }
sold-out-add = Marcar un article com a esgotat
sold-out-title = Què s'ha acabat?
sold-out-ask = { $name }: s'ha acabat?
sold-out-stops = Cap cambrer en podrà demanar més fins que ho reposis.
sold-out-still =
    { $count ->
        [one] Compte: encara n'has de fer per a la taula { $tables }.
       *[other] Compte: encara n'has de fer per a les taules { $tables }.
    }
sold-out-now = S'ha acabat
sold-out-some = O encara en queden
sold-out-how-many = Quants?
sold-out-save = Desar
sold-out-none = Cap article amb aquest nom.
sold-out-restock = Reposar
sold-out-gone = Esgotat. Toca per reposar
sold-out-left =
    { $count ->
        [one] En queda { $count }
       *[other] En queden { $count }
    }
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
admin-pin-mismatch = Els dos PIN no coincideixen.
admin-pin-again = Repeteix el PIN nou
admin-pin-none = El local encara no té PIN d'encarregat. Sense PIN, ningú podrà tornar a entrar a Administració.
admin-pin-unsure = S'ha perdut la connexió mentre es desava. El PIN potser ja ha canviat: prova el nou i l'anterior.
admin-pin-set = Posar el PIN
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
link-address = Adreça
link-warning = El codi val 10 minuts i un sol dispositiu. El QR porta la contrasenya del wifi: ensenya'l només al teu equip.
link-new = Codi nou
refused-offline = Cal connexió amb el servidor. Torna-ho a provar quan torni el wifi.
refused-queue = Encara hi ha coses per enviar. Espera que surtin.
refused-other = Ara no es pot fer.
shift-channel = Torn en marxa
shift-on =
    { ELIDES($name) ->
        [yes] Torn d'{ $name }
       *[no] Torn de { $name }
    }
shift-end = Acabar el torn
shift-end-title =
    { ELIDES($name) ->
        [yes] Acabar el torn d'{ $name }?
       *[no] Acabar el torn de { $name }?
    }
shift-end-text = L'app preguntarà qui treballa.
shift-end-drafts =
    { $count ->
        [one] Hi ha una taula amb una comanda a mitges. Envia-la o descarta-la abans d'acabar el torn: si no, sortirà amb el nom de qui vingui després.
       *[other] Hi ha { $count } taules amb una comanda a mitges. Envia-les o descarta-les abans d'acabar el torn: si no, sortiran amb el nom de qui vingui després.
    }
shift-end-tables = Anar a les taules
shift-end-offline = No hi ha connexió: no es pot començar cap torn fins que torni el wifi.
shift-end-waiting =
    { $count ->
        [one] Queda una cosa per enviar. No es perd i surt amb el teu nom.
       *[other] Queden { $count } coses per enviar. No es perden i surten amb el teu nom.
    }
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
nav-role = Rol
admin-nav-articles = Carta
admin-nav-menu = Menú
admin-nav-staff = Equip
admin-nav-devices = Aparells
admin-menu-title = Menú del dia
article-search = Buscar article
article-all = Tot
article-none = Cap article amb aquest nom.
article-add = Article
article-usual = Surt a Habituals
article-colour = Color de { $category }
article-colour-choice = Color { $number }
order-usual = Habituals
article-available = { $name } disponible
article-sold-out = Esgotat
article-left = En queden { $count }
article-missing-allergens = Falten al·lèrgens
article-new = Article nou
article-edit = Editar article
article-name = Nom
article-price = Preu (€)
article-units = Unitats avui
article-no-limit = Sense límit
article-family = Família
article-goes-to = Surt a
article-goes-bar = Barra
article-goes-first = Cuina, 1r
article-goes-second = Cuina, 2n
article-goes-third = Cuina, 3r
article-components = Components
article-component-new = Nou component
article-component-hint = Ex.: ceba, tomàquet
article-component-add = Afegir component
article-component-allergens = Al·lèrgens de { $name }
article-component-remove = Treure { $name } dels components
article-allergens = Al·lèrgens
article-allergens-change = Canviar
article-allergens-unreviewed = Sense revisar
article-allergens-none = No en té cap
article-variations = Variacions
article-variation-name = Nom de la variació
article-variation-hint = Ex.: Punt
article-variation-remove = Treure la variació { $name }
article-variation-add = Afegir variació
article-variation-required = Obligatòria, només una
article-option = Opció { $number }
article-option-supplement = Suplement de l'opció { $number }
article-option-add = Afegir opció
article-option-remove = Treure l'opció { $number }
article-delete = Eliminar article
article-delete-title = Eliminar { $name }?
article-delete-text = Desapareixerà de la carta. Si només s'ha acabat avui, marca'l com a esgotat.
article-delete-yes = Eliminar
admin-save = Desar
admin-cancel = Cancel·lar
admin-leave-title = Sortir sense desar?
admin-leave-text = Perdràs els canvis de { $name }.
admin-leave-new = Perdràs els canvis de l'article nou.
admin-leave-yes = Sortir sense desar
admin-not-saved = El servidor no ha desat un canvi. Torna'l a fer.
admin-understood = D'acord
allergen-help = Un toc: en conté. Dos: traces. Tres: res.
allergen-close = Tancar sense desar
allergen-done = Fet
allergen-contains = En conté
allergen-traces = Traces
admin-remove = Treure
admin-menu-full = Sencer (€)
admin-menu-half = Mig menú (€)
admin-menu-extra-dish = Plat extra (€)
admin-menu-starter = Primers
admin-menu-main = Segons
admin-menu-dessert = Postres
admin-menu-drink = Beguda
admin-menu-add = Afegir plat
admin-menu-supplement = + €
admin-menu-activate = Activar per avui
admin-menu-active = ✓ Actiu avui
admin-menu-activate-title = Activar el menú?
admin-menu-activate-text = Els cambrers l'oferiran a partir d'ara.
admin-bar-help = Per a clients sense taula. La barra només hi pren comandes aquí.
admin-bar-add = Afegir la taula Barra
admin-bar-remove = Treure la taula Barra
admin-bar-remove-title = Treure la taula Barra?
admin-table-count = Taules: { $count }
admin-table-add = Afegir una taula: { $zone }
admin-table-remove = Treure una taula: { $zone }
admin-table-remove-title = Treure la taula { $name }?
admin-table-remove-text = Desapareixerà de les pantalles dels cambrers.
admin-staff-add = Afegir cambrer
admin-staff-pin = PIN nou
admin-staff-pin-hint = 4 a 8 xifres
admin-staff-remove-title = Treure { $name }?
admin-staff-remove-text = El seu PIN deixarà de funcionar ara mateix. Les seves taules obertes continuen.
admin-link-device = Vincular dispositiu
admin-menu-copy = Copiar l'últim menú
admin-menu-copy-title = Copiar l'últim menú?
admin-menu-copy-text = Substituirà els plats que hi ha ara en aquesta pantalla.
admin-menu-copy-yes = Copiar
admin-wifi = Wifi del local
admin-wifi-help = Escriu-lo un cop. Els dispositius nous s'hi connectaran sols en escanejar el QR.
admin-wifi-name = Nom del wifi
admin-wifi-saved = Desada, escriu per canviar-la
admin-wifi-open = Xarxa oberta, sense contrasenya
admin-wifi-server = Servidor Lola
admin-wifi-detected = Es detecta sol. No cal internet.
admin-backup = Còpia de seguretat
admin-backup-last = Última còpia: { $when }
admin-backup-never = Encara no hi ha cap còpia.
admin-backup-failed = La còpia ha fallat { $when }.
admin-device-connected = Connectat
admin-device-away = No connectat
admin-device-seen = Vist { $ago }
admin-device-clock = Rellotge desajustat { $count } min
admin-device-this = Aquest dispositiu
admin-unlink = Desvincular
admin-unlink-label = Desvincular { $name }
admin-unlink-title = Desvincular { $name }?
admin-unlink-text = Deixarà de rebre i enviar comandes. Per tornar-lo a fer servir, l'hauràs de vincular de nou.


section-empty-tag = Buida
section-next = Següent
section-wait = Espera
section-out = Surt ara
section-unsent = No enviat
section-served = Servit
section-at-kitchen = A cuina
section-at-bar = A barra
section-flip-hold = { $section }: surt ara. Tocar perquè esperi
section-flip-send = { $section }: espera. Tocar perquè surti ara
section-numbered = { $section } { $number }
section-empty = Arrossega-hi plats o begudes
section-remove = Treure { $section }
section-new = + Nova secció
section-new-drop = Deixa-ho aquí: secció nova
torns-per = Per torns
torns-junt = Tot junt
move-grip = Moure { $name } a una altra secció
move-gone = { $section }: ja ha marxat
send-now = Que surti ara
move-when = Quan surt?
move-new = Nova secció
move-now = Ara, amb les begudes
move-info-waiting = Espera: { $section }
move-info-unsent = Pendent d'enviar
move-info-bar = Ja és a barra
move-info-kitchen = Ja és a cuina
line-change = Canviar
line-serve = Portat
line-preparing = Preparant
line-ready = Preparat
line-served = Servit
menu-persons = Menú { $numbers }
march = Marxar
march-undo = Desfer: marxa { $section }
march-name-first = el primer
march-name-starters = primers
march-name-mains = segons
march-name-extra = torn extra
march-name-desserts = postres
cancel-one = Anul·la
cancel-one-of = Anul·la 1
cancel-all = Anul·la els { $count }
cancel-ask = Anul·lar { $count } { $name }?
cancel-preparing = Cuina ja ho està preparant. Rebran l'avís, però potser ja està fet.
cancel-preparing-bar = Barra ja ho està preparant. Rebran l'avís, però potser ja està fet.
cancel-ready = Ja està fet. Rebran l'avís de no portar-ho.
cancel-back = Enrere
cancel-yes = Sí, anul·la
hold-ask = Deixar { $name } en espera?
hold-yes = Sí, que esperi
serve-title = Per portar
serve-banner = Per portar: { $count ->
    [1] taula
   *[other] taules
    } { $tables }
serve-table = Taula { $name }
serve-kitchen = A cuina, fa { $minutes } min
serve-bar = A barra
serve-done = Portat
serve-done-at = Portat a la taula { $name }
serve-all-done = Tot portat.
serve-undo = Desfer: taula { $name } portada
note-label = Nota
note-example = Ex.: la salsa a part
special-example = Escriu-ho com ho diries a cuina
special-price-example = 0,00
goes-kitchen = Va a cuina
goes-bar = Va a barra
menu-noted = (nota)

bill-reprice = Canvia el preu
bill-button = Compte
bill-title = Compte taula { $name }
bill-mode-equal = Parts iguals
bill-mode-items = Per articles
bill-left = Falta per pagar
bill-no-receipt = Lola no emet tiquets ni factures.
bill-people = Persones
bill-people-less = Una persona menys
bill-people-more = Una persona més
bill-per-person = per persona, exacte
bill-uneven = { $first ->
    [one] 1 paga { $amount }
   *[other] { $first } paguen { $amount }
} i { $second ->
    [one] 1 paga { $rest }
   *[other] { $second } paguen { $rest }
}
bill-items-paid = Ja pagat per articles: { $amount }. Es divideix la resta.
bill-tap-paid = Toca qui ja ha pagat
bill-person = Persona { $number }
bill-paid = Pagat
bill-tap-items = Toca el que paga la persona { $number }
bill-units-left = { $count ->
    [one] 1 pendent
   *[other] { $count } pendents
    }
bill-parts-left = { $count ->
    [one] 1 part pendent
   *[other] { $count } parts pendents
    }
bill-picked = { $taken } de { $left }
bill-picked-parts = { $taken } de { $count ->
    [one] 1 part
   *[other] { $count } parts
}
bill-share = Compartir
bill-share-of = Compartir { $name }
bill-between = Entre { $number }
bill-charge-next = Cobrat { $amount }, següent
bill-choose = Tria què paga
bill-only-equal = El que falta només es pot cobrar a parts iguals.
bill-close = Tancar la taula
bill-close-ask = Tancar la taula { $name }?
bill-unserved = Encara falta servir: { $items }.
bill-unsent = Hi ha articles a mitges que no s'han enviat.
order-table-changed = Aquesta taula s'ha tancat des que has començat aquesta comanda.
order-send-anyway = Envia igualment
order-discard = Descarta
bill-close-yes = Sí, tanca
bill-closed-undo = Desfer: taula { $name } tancada
bill-was-closed = Aquesta taula ja està tancada.
bill-split-ask = { $name }: entre quants?
bill-split-more = Més persones, escriure el número
bill-split-how-many = Quantes persones?
bill-split-none = No compartir
bill-unpriced-title = Falta un preu per poder cobrar
bill-unpriced-hint = Posa 0 si convida la casa.
bill-special = Comanda especial
bill-special-each = Especial, preu de cada un
bill-continue = Continuar al compte
bill-already-paid = Ja cobrada.
bill-changed = El compte ha canviat. Torna-ho a mirar.
bill-price-covered = El que ja s'ha cobrat passa d'aquest preu. Per canviar-lo, desfés abans un pagament.
bill-payments = Cobraments
bill-equal-part = Part d'una divisió entre { $number }

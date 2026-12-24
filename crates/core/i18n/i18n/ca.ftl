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
pair-title = Vincula aquest aparell
pair-help = Connecta't al wifi del local i escriu l'adreça i el codi.
pair-address = Adreça del servidor
pair-code = Codi
pair-name = Nom de l'aparell
pair-button = Vincula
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
station-kitchen = Cuina
station-bar = Barra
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
        [first] Marxa el primer
        [starters] Marxen els entrants
        [mains] Marxen els segons
        [desserts] Marxen les postres
       *[extra] Marxa l'extra
    }
station-cancelled-banner = Plat anul·lat
station-seen-cancelled = Vist, anul·lat
bar-no-table = Falta la taula de la barra. L'ha d'afegir l'administració.
station-contains = Conté { $names }
station-traces = Traces de { $names }
station-unreviewed = Al·lèrgens sense revisar
station-removed = Sense { $name }
station-moved = { $table }: { $name } passa de { $from } a { $to }
station-changed = { $table }: { $name } canvia de grup
station-cancelled = { $table }: anul·lat, { $name }
station-undone = { $table }: torna a esperar, { $name }
station-allergies = { $table }: al·lèrgia afegida, { $names }
station-merged = { $table }: comandes ajuntades
station-skipped = { $table }: hi ha línies que no han entrat
allergies-bar = Al·lèrgia: { $names }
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
sold-out = Esgotat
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
close = Tancar
done = Fet
search = Buscar

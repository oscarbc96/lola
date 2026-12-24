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
send = Enviar
review = Revisar
review-count = Revisar { $count }
review-title = Comanda, taula { $name }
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
note = Nota
note-hint = Nota per a cuina
notes = Notes
required = Cal triar
missing-choice = Falta triar: { $name }
without = Sense { $name }
remove-hint = Toca per treure
hint-choose = tria
hint-options = opcions
sold-out = Esgotat
available-again = Torna a haver-n'hi
left = En queden { $count }
unreviewed = Sense revisar
search = Cercar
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
clash-contains = Conté al·lèrgia
clash-traces = Traces
clash-unknown = Falten al·lèrgens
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
unsent-tag = No enviada
special-tag = Especial

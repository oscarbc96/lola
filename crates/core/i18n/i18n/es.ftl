time-just-now = ahora mismo
time-minutes-ago =
    { $count ->
        [one] hace { $count } minuto
       *[other] hace { $count } minutos
    }
time-hours-ago =
    { $count ->
        [one] hace { $count } hora
       *[other] hace { $count } horas
    }
time-days-ago =
    { $count ->
        [one] hace { $count } día
       *[other] hace { $count } días
    }
money = { $amount } €
table-free = Libre
table-busy = Ocupada
table-draft = A medias
table-ready = Para llevar
table-sending = Enviando
table-unsent = No enviada
banner-offline = Sin wifi. Sigue: todo se enviará solo cuando vuelva.
banner-wrong-server = Este no es el servidor vinculado.
banner-unlinked = Administración ha desvinculado este aparato.
banner-kitchen = Cocina no está conectada: avísala de palabra.
banner-bar = La barra no está conectada: avísala de palabra.
tables-title = Mesas
table-title = Mesa { $name }
zone-inside = Interior
zone-terrace = Terraza
zone-bar = Barra
zone-free =
    { $count ->
        [one] { $count } libre
       *[other] { $count } libres
    }
section-now = Ahora
course-first = Primero
course-starters = Entrantes
course-mains = Segundos
course-extra = Extra
course-desserts = Postres
table-empty = Sin comandas.
order-unsent = Comanda no enviada. Cocina aún no la ve. Se enviará sola cuando vuelva el wifi.
back = Atrás
undo = Deshacer
loading = Cargando…
pair-title = Vincula este aparato
pair-help = Conéctate al wifi del local y escribe la dirección y el código.
pair-address = Dirección del servidor
pair-code = Código
pair-name = Nombre del aparato
pair-button = Vincular
pair-bad-code = El código no es válido.
pair-wrong-server = Es otro servidor.
pair-unreachable = No hay ningún servidor en esa dirección.
pair-refused = El servidor no ha aceptado el código.
pair-failed = No se ha podido vincular.
error-offline = La conexión se ha cortado antes de la respuesta.
error-unsupported-version = La aplicación y el servidor tienen versiones que no van juntas.
error-bad-frame = El servidor no ha entendido la petición.
error-not-authenticated = El dispositivo todavía no se ha identificado. Vuelve a probar.
error-bad-credentials = El servidor no reconoce este dispositivo.
error-bad-pairing-code = El código no es válido.
error-unlinked = Administración ha desvinculado este dispositivo.
error-wrong-pin = PIN incorrecto.
error-no-pin = Todavía no hay ningún PIN.
error-invalid-pin = Un PIN tiene de 4 a 8 cifras.
error-too-many-attempts = Demasiados PIN incorrectos. Espera unos minutos.
error-no-shift = Primero empieza el turno.
error-no-admin-session = Vuelve a escribir el PIN de administración.
error-forbidden = Este dispositivo no puede hacer eso.
error-storage-full = El servidor no ha podido guardarlo: no se ha hecho.
error-internal = El servidor ha tenido un problema.
send = Enviar
review = Revisar
review-count = Revisar { $count }
review-title = Comanda, mesa { $name }
review-add = Añadir más artículos
add = Añadir
add-priced = Añadir { $price }
remove-one = Quitar uno
add-one = Añadir uno
close = Cerrar
save = Guardar
done = Hecho
next = Siguiente
menu-tab = Menú
note = Nota
note-hint = Nota para cocina
notes = Notas
required = Hay que elegir
missing-choice = Falta elegir: { $name }
without = Sin { $name }
remove-hint = Toca para quitar
hint-choose = elige
hint-options = opciones
sold-out = Agotado
available-again = Vuelve a haber
left = Quedan { $count }
unreviewed = Sin revisar
search = Buscar
search-hint = Dos letras bastan
search-empty = No se ha encontrado nada
special = Comanda especial
special-what = ¿Qué quieren?
special-price = Precio (€), o se pide al cobrar
special-bad-price = Ese precio no es válido.
station-kitchen = Cocina
station-bar = Barra
allergies = Alergias
allergies-title = Alergias, mesa { $name }
allergies-bar = Alergia: { $names }
allergies-change = Cambiar
allergies-none = Ninguna alergia
clash-contains = Contiene alérgeno
clash-traces = Trazas
clash-unknown = Faltan alérgenos
allergen-gluten = Gluten
allergen-crustaceans = Crustáceos
allergen-eggs = Huevos
allergen-fish = Pescado
allergen-peanuts = Cacahuetes
allergen-soybeans = Soja
allergen-milk = Leche
allergen-nuts = Frutos secos
allergen-celery = Apio
allergen-mustard = Mostaza
allergen-sesame = Sésamo
allergen-sulphites = Sulfitos
allergen-lupin = Altramuces
allergen-molluscs = Moluscos
menu-diner = Persona { $number }
menu-diner-add = Una persona más
menu-same = Igual que el { $number }
menu-choose = Elige los platos
menu-half = Medio menú
menu-full = Menú
menu-starter = Primeros
menu-main = Segundos
menu-dessert = Postres
menu-drink = Bebida
repeat-round = Repetir ronda
edit-round = Editar
move-table = Cambiar de mesa
move-to = Mesa { $name }
move-none = No hay ninguna mesa libre.
unsent-tag = No enviada
special-tag = Especial

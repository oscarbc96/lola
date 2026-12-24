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
station-kitchen = Cocina
station-bar = Barra
station-summary =
    { $count ->
        [one] { $count } comanda por preparar, la más antigua primero
       *[other] { $count } comandas por preparar, la más antigua primero
    }
station-minutes = { $count } min
station-who-terrace = { $name }, terraza
station-taken-at = Tomada a las { $time }
station-now = Ahora: { $course }
station-later = Después: { $course }. No prepares
station-later-mixed = Después. No prepares
station-preparing = Preparando
station-ready = Listo
station-finish = Todo preparado
station-ready-title = Preparado, pendiente de llevar
station-waiting-title = Esperan el Marcha del camarero
station-not-yet = Todavía no está
station-just-now = Ahora
station-seen = Visto
station-marched =
    { $course ->
        [first] Marcha el primero
        [starters] Marchan los entrantes
        [mains] Marchan los segundos
        [desserts] Marchan los postres
       *[extra] Marcha el extra
    }
station-cancelled-banner = Plato anulado
station-seen-cancelled = Visto, anulado
bar-no-table = Falta la mesa de la barra. La tiene que añadir administración.
station-contains = Contiene { $names }
station-traces = Trazas de { $names }
station-unreviewed = Alérgenos sin revisar
station-removed = Sin { $name }
station-moved = { $table }: { $name } pasa de { $from } a { $to }
station-changed = { $table }: { $name } cambia de grupo
station-cancelled = { $table }: anulado, { $name }
station-undone = { $table }: vuelve a esperar, { $name }
station-allergies = { $table }: alergia añadida, { $names }
station-merged = { $table }: comandas juntadas
station-skipped = { $table }: hay líneas que no han entrado
allergies-bar = Alergia: { $names }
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
pending-title = Pendientes de cobrar
pending-preparing = Preparando bebidas
pending-serve = Bebidas por llevar
pending-part = Falta una parte
pending-served = Todo preparado
pending-bill = { $table }. Total { $total }, ya pagado { $paid }
pending-charge = Cobrado { $amount }, cerrar
pending-unserved = Todavía quedan cosas por llevar. ¿Cerrar igualmente?
pending-unpriced = Falta un precio: hay que ponerlo antes de cobrar.
pending-offline = Sin conexión no se puede cobrar.
pending-undo = Deshacer: { $table } cobrada
bar-order = Comanda para la barra
bar-send = Enviar
sold-out = Agotado
sold-out-add = Marcar un artículo como agotado
sold-out-title = ¿Qué se ha acabado?
sold-out-ask = { $name }: ¿se ha acabado?
sold-out-stops = Ningún camarero podrá pedir más hasta que lo repongas.
sold-out-still =
    { $count ->
        [one] Atención: aún tienes que hacer para la mesa { $tables }.
       *[other] Atención: aún tienes que hacer para las mesas { $tables }.
    }
sold-out-now = Se ha acabado
sold-out-some = O todavía quedan
sold-out-how-many = ¿Cuántos?
sold-out-save = Guardar
sold-out-none = Ningún artículo con ese nombre.
sold-out-restock = Reponer
sold-out-gone = Agotado. Toca para reponer
sold-out-left =
    { $count ->
        [one] Queda { $count }
       *[other] Quedan { $count }
    }
close = Cerrar
done = Hecho
search = Buscar

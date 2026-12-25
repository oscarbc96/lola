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
pair-address = Dirección del servidor
pair-code = Código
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
pair-no-address = Escribe la dirección del servidor.
pair-code-expired = El código no es válido o ha caducado. Pide otro.
scan-title = Vincula este dispositivo
scan-help = Escanea el QR de Administración. Conecta el wifi y lo configura todo. Si Android pregunta por el wifi, acepta.
scan-camera = Para escanear hace falta la cámara. Dale permiso o escribe el código.
scan-type = Escribir el código
code-title = Escribe el código
code-help = Conéctate antes al wifi del local. La dirección y el código salen debajo del QR.
key-erase = Borra
setup-title = Configurando
setup-ready = Todo listo
setup-wifi = Wifi
setup-own-wifi = El que ya tiene el dispositivo
setup-server = Servidor
setup-server-detail = El del local
setup-data = Datos
setup-data-detail = Carta, menú y mesas
setup-role = Rol
setup-start = Empezar
permission-title = Hace falta permiso para la red local
permission-help = Lola habla con el servidor del local por el wifi, sin internet. Android lo llama «dispositivos cercanos». Sin este permiso no puede enviar comandas.
permission-button = Dar permiso
permission-denied = Sin el permiso no se puede conectar. Si Android ya no pregunta, dalo en Ajustes.
permission-revoked = El permiso se ha retirado y Lola ha perdido el servidor. Vuelve a darlo.
permission-settings = Abrir Ajustes
permission-later = Seguir sin conexión
wifi-help = Android te preguntará si quieres guardar el wifi del local. Acepta.
wifi-join = Conectar el wifi
wifi-typed-help = Abre el wifi, elige esta red y escribe la contraseña. Después vuelve aquí.
wifi-password = Contraseña
wifi-open = Abrir el wifi
wifi-joined = Ya estoy conectado
wifi-refused = Sin el wifi del local no se puede vincular. Vuelve a probar y acepta.
wifi-failed = Android no ha podido guardar el wifi. Conéctate desde Ajustes y vuelve.
role-title = Cambiar de rol
role-help = Conectado a { $address } por el wifi del local. Toca un rol y se abre su pantalla.
role-waiter = Camarero
role-waiter-detail = Mesas, comandas y cobrar
role-kitchen = Cocina
role-kitchen-detail = Platos por preparar
role-bar = Barra
role-bar-detail = Bebidas y mesas por cobrar
role-admin = Administración
role-admin-detail = Carta, menú, equipo y aparatos
role-now = Ahora
role-with-pin = Con PIN
admin-pin-title = PIN de encargado
admin-pin-help = Hace falta para abrir Administración.
pin-enter = Entrar
who-title = ¿Quién eres?
who-change-role = Cambiar de rol
who-change = Cambiar de camarero
who-empty = Todavía no hay nadie en el equipo. Añádelo desde Administración.
who-pin = Tu PIN
link-title = Vincular dispositivo
link-role = Qué hará el dispositivo nuevo
link-help = Abre Lola en el dispositivo nuevo y escanea. Se conecta al wifi y queda configurado solo.
link-no-camera = Sin cámara
link-address = Dirección
link-warning = El código vale 10 minutos y un solo dispositivo. El QR lleva la contraseña del wifi: enséñalo solo a tu equipo.
link-new = Código nuevo
refused-offline = Hace falta conexión con el servidor. Vuelve a probar cuando vuelva el wifi.
refused-queue = Todavía hay cosas por enviar. Espera a que salgan.
refused-other = Ahora no se puede hacer.
shift-channel = Turno en marcha
shift-on = Turno de { $name }
ready-title = Para llevar
ready-line = { $name }, mesa { $table }
update-notice = Hay una versión nueva
update-install = Actualizar
update-downloading = Descargando…
update-failed = No se ha podido descargar. Vuelve a probar.
update-storage = No se ha podido guardar. Libera espacio en el teléfono.
update-permission = Para actualizar, Android tiene que dejar que Lola instale apps. Actívalo en los ajustes y vuelve: Android te pedirá confirmación.
update-permission-open = Abrir los ajustes
update-later = Ahora no
nav-role = Rol
admin-nav-articles = Carta
admin-nav-menu = Menú
admin-nav-staff = Equipo
admin-nav-devices = Aparatos
admin-menu-title = Menú del día
article-search = Buscar artículo
article-all = Todo
article-none = Ningún artículo con ese nombre.
article-add = Artículo
article-available = { $name } disponible
article-sold-out = Agotado
article-left = Quedan { $count }
article-missing-allergens = Faltan alérgenos
article-new = Artículo nuevo
article-edit = Editar artículo
article-name = Nombre
article-price = Precio (€)
article-units = Unidades hoy
article-no-limit = Sin límite
article-family = Familia
article-goes-to = Sale en
article-goes-bar = Barra
article-goes-first = Cocina, 1º
article-goes-second = Cocina, 2º
article-goes-third = Cocina, 3º
article-components = Componentes
article-component-new = Nuevo componente
article-component-hint = Ej.: cebolla, tomate
article-component-add = Añadir componente
article-component-allergens = Alérgenos de { $name }
article-component-remove = Quitar { $name } de los componentes
article-allergens = Alérgenos
article-allergens-change = Cambiar
article-allergens-unreviewed = Sin revisar
article-allergens-none = No tiene ninguno
article-variations = Variaciones
article-variation-name = Nombre de la variación
article-variation-hint = Ej.: Punto
article-variation-remove = Quitar la variación { $name }
article-variation-add = Añadir variación
article-variation-required = Obligatoria, solo una
article-option = Opción { $number }
article-option-supplement = Suplemento de la opción { $number }
article-option-add = Añadir opción
article-option-remove = Quitar la opción { $number }
article-delete = Eliminar artículo
article-delete-title = ¿Eliminar { $name }?
article-delete-text = Desaparecerá de la carta. Si solo se ha acabado hoy, márcalo como agotado.
article-delete-yes = Eliminar
admin-save = Guardar
admin-cancel = Cancelar
admin-leave-title = ¿Salir sin guardar?
admin-leave-text = Perderás los cambios de { $name }.
admin-leave-new = Perderás los cambios del artículo nuevo.
admin-leave-yes = Salir sin guardar
admin-not-saved = El servidor no ha guardado un cambio. Vuelve a hacerlo.
admin-understood = De acuerdo
allergen-help = Un toque: contiene. Dos: trazas. Tres: nada.
allergen-close = Cerrar sin guardar
allergen-done = Hecho
allergen-contains = Contiene
allergen-traces = Trazas
admin-remove = Quitar
admin-menu-full = Entero (€)
admin-menu-half = Medio menú (€)
admin-menu-extra-dish = Plato extra (€)
admin-menu-starter = Primeros
admin-menu-main = Segundos
admin-menu-dessert = Postres
admin-menu-drink = Bebida
admin-menu-add = Añadir plato
admin-menu-supplement = + €
admin-menu-activate = Activar para hoy
admin-menu-active = ✓ Activo hoy
admin-menu-activate-title = ¿Activar el menú?
admin-menu-activate-text = Los camareros lo ofrecerán desde ahora.
admin-bar-help = Para clientes sin mesa. La barra solo toma comandas aquí.
admin-bar-add = Añadir la mesa Barra
admin-bar-remove = Quitar la mesa Barra
admin-bar-remove-title = ¿Quitar la mesa Barra?
admin-table-count = Mesas: { $count }
admin-table-add = Añadir una mesa: { $zone }
admin-table-remove = Quitar una mesa: { $zone }
admin-table-remove-title = ¿Quitar la mesa { $name }?
admin-table-remove-text = Desaparecerá de las pantallas de los camareros.
admin-staff-add = Añadir camarero
admin-staff-pin = PIN nuevo
admin-staff-pin-hint = 4 a 8 cifras
admin-staff-remove-title = ¿Quitar a { $name }?
admin-staff-remove-text = Su PIN dejará de funcionar ahora mismo. Sus mesas abiertas siguen.
admin-link-device = Vincular dispositivo
admin-wifi = Wifi del local
admin-wifi-help = Escríbelo una vez. Los dispositivos nuevos se conectarán solos al escanear el QR.
admin-wifi-name = Nombre del wifi
admin-wifi-server = Servidor Lola
admin-backup = Copia de seguridad
admin-backup-last = Última copia: { $when }
admin-backup-never = Todavía no hay ninguna copia.
admin-backup-failed = La copia falló { $when }.
admin-device-connected = Conectado
admin-device-away = No conectado
admin-device-clock = Reloj desajustado { $count } min
admin-device-this = Este dispositivo
admin-unlink = Desvincular
admin-unlink-label = Desvincular { $name }
admin-unlink-title = ¿Desvincular { $name }?
admin-unlink-text = Dejará de recibir y enviar comandas. Para volver a usarlo, habrá que vincularlo de nuevo.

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
banner-refused = Mesa { $name }: se ha rechazado la comanda. No se ha enviado, revísala.
banner-allergies-refused = Mesa { $name }: se ha rechazado el cambio de alergias. Se mantienen en este móvil: revísalas.
banner-move-refused = Mesa { $name }: no se ha podido cambiar a la mesa { $to }. Sigue en la { $name }.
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
section-now = Bebidas
course-first = Primero de todo
course-starters = Primeros
course-mains = Segundos
course-extra = Turno extra
course-desserts = Postres
table-empty = Sin comandas.
order-unsent = Comanda no enviada. Cocina aún no la ve. Se enviará sola cuando vuelva el wifi.
back = Atrás
undo = Deshacer
app-loading = Cargando…
start-failed = Lola no se ha podido abrir. Ciérrala y vuelve a abrirla.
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
send = Enviar
review = Revisar
review-count = Revisar { $count }
review-title = Revisar mesa { $name }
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
notes = Notas
missing-choice = Falta elegir: { $name }
without = Sin { $name }
remove-hint = Lleva (toca para quitar)
hint-choose = elige
hint-options = opciones
sold-out = Agotado
available-again = Vuelve a haber
left = Quedan { $count }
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
allergies-note = Quién o qué más
allergies-note-hint = Ej.: menú 2, muy grave
allergens-contains = Alérgenos
allergens-none = Alérgenos: ninguno
allergens-option = Según la opción
clash-traces = Trazas
clash-unknown = Faltan alérgenos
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
station-now-mixed = Ahora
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
        [first] Marcha el primero de todo
        [starters] Marchan los primeros
        [mains] Marchan los segundos
        [desserts] Marchan los postres
       *[extra] Marcha el extra
    }
station-cancelled-banner = Plato anulado
station-seen-cancelled = Visto, anulado
bar-no-table = Falta la mesa de la barra. La tiene que añadir administración.
station-contains = Contiene { $names }
station-traces = Trazas de { $names }
station-options = Según la opción: { $names }
station-unreviewed = Alérgenos sin revisar
station-removed = Sin { $name }
station-moved = { $table }: { $name } pasa de { $from } a { $to }
station-changed = { $table }: { $name } cambia de grupo
station-cancelled = { $table }: anulado, { $name }
station-undone = { $table }: vuelve a esperar, { $name }
station-allergies = { $table }: alergia añadida, { $names }
station-allergy-note = { $table }: nota de alergia, { $note }
station-allergy-note-gone = { $table }: sin nota de alergia
station-merged = { $table }: comandas juntadas
station-skipped = { $table }: hay líneas que no han entrado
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
sold-out-button =
    { $count ->
        [0] Agotado
       *[other] Agotado ({ $count })
    }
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
admin-pin-mismatch = Los dos PIN no coinciden.
admin-pin-again = Repite el PIN nuevo
admin-pin-none = El local todavía no tiene PIN de encargado. Sin PIN, nadie podrá volver a entrar en Administración.
admin-pin-unsure = Se ha perdido la conexión al guardar. Puede que el PIN ya haya cambiado: prueba el nuevo y el anterior.
admin-pin-set = Poner el PIN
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
shift-end = Terminar el turno
shift-end-title = ¿Terminar el turno de { $name }?
shift-end-text = La app preguntará quién trabaja.
shift-end-drafts =
    { $count ->
        [one] Hay una mesa con una comanda a medias. Envíala o descártala antes de terminar el turno: si no, saldrá con el nombre de quien venga después.
       *[other] Hay { $count } mesas con una comanda a medias. Envíalas o descártalas antes de terminar el turno: si no, saldrán con el nombre de quien venga después.
    }
shift-end-tables = Ir a las mesas
shift-end-offline = No hay conexión: no se puede empezar ningún turno hasta que vuelva el wifi.
shift-end-waiting =
    { $count ->
        [one] Queda una cosa por enviar. No se pierde y sale a tu nombre.
       *[other] Quedan { $count } cosas por enviar. No se pierden y salen a tu nombre.
    }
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
article-usual = Sale en Habituales
article-colour = Color de { $category }
article-colour-choice = Color { $number }
order-usual = Habituales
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
admin-menu-copy = Copiar el último menú
admin-menu-copy-title = ¿Copiar el último menú?
admin-menu-copy-text = Sustituirá los platos que hay ahora en esta pantalla.
admin-menu-copy-yes = Copiar
admin-wifi = Wifi del local
admin-wifi-help = Escríbelo una vez. Los dispositivos nuevos se conectarán solos al escanear el QR.
admin-wifi-name = Nombre del wifi
admin-wifi-saved = Guardada, escribe para cambiarla
admin-wifi-open = Red abierta, sin contraseña
admin-wifi-server = Servidor Lola
admin-wifi-detected = Se detecta solo. No hace falta internet.
admin-backup = Copia de seguridad
admin-backup-last = Última copia: { $when }
admin-backup-never = Todavía no hay ninguna copia.
admin-backup-failed = La copia falló { $when }.
admin-device-connected = Conectado
admin-device-away = No conectado
admin-device-seen = Visto { $ago }
admin-device-clock = Reloj desajustado { $count } min
admin-device-this = Este dispositivo
admin-unlink = Desvincular
admin-unlink-label = Desvincular { $name }
admin-unlink-title = ¿Desvincular { $name }?
admin-unlink-text = Dejará de recibir y enviar comandas. Para volver a usarlo, habrá que vincularlo de nuevo.


section-empty-tag = Vacía
section-next = Siguiente
section-wait = Espera
section-out = Sale ahora
section-unsent = Sin enviar
section-served = Servido
section-at-kitchen = En cocina
section-at-bar = En barra
section-flip-hold = { $section }: sale ahora. Tocar para que espere
section-flip-send = { $section }: espera. Tocar para que salga ahora
section-numbered = { $section } { $number }
section-empty = Arrastra aquí platos o bebidas
section-remove = Quitar { $section }
section-new = + Nueva sección
section-new-drop = Suéltalo aquí: sección nueva
torns-per = Por turnos
torns-junt = Todo junto
move-grip = Mover { $name } a otra sección
move-gone = { $section }: ya ha salido
send-now = Que salga ya
move-when = ¿Cuándo sale?
move-new = Nueva sección
move-now = Ahora, con las bebidas
move-info-waiting = Espera: { $section }
move-info-unsent = Pendiente de enviar
move-info-bar = Ya está en barra
move-info-kitchen = Ya está en cocina
line-change = Cambiar
line-serve = Servido
line-preparing = Preparando
line-ready = Preparado
line-served = Servido
menu-persons = Menú { $numbers }
march = Marchar
march-undo = Deshacer: marcha { $section }
march-name-first = el primero
march-name-starters = primeros
march-name-mains = segundos
march-name-extra = turno extra
march-name-desserts = postres
cancel-one = Anular
cancel-one-of = Anular 1
cancel-all = Anular los { $count }
cancel-ask = ¿Anular { $count } { $name }?
cancel-preparing = Cocina ya lo está preparando. Recibirán el aviso, pero quizá ya esté hecho.
cancel-preparing-bar = La barra ya lo está preparando. Recibirán el aviso, pero quizá ya esté hecho.
cancel-ready = Ya está hecho. Recibirán el aviso de no llevarlo.
cancel-back = Atrás
cancel-yes = Sí, anular
hold-ask = ¿Dejar { $name } en espera?
hold-yes = Sí, que espere
serve-title = Para llevar
serve-banner = Para llevar: { $count ->
    [1] mesa
   *[other] mesas
    } { $tables }
serve-table = Mesa { $name }
serve-kitchen = En cocina, hace { $minutes } min
serve-bar = En barra
serve-done = Llevado
serve-done-at = Llevado a la mesa { $name }
serve-all-done = Todo llevado.
serve-undo = Deshacer: mesa { $name } servida
note-label = Nota
note-example = Ej.: la salsa aparte
special-example = Escríbelo como se lo dirías a cocina
special-price-example = 0,00
goes-kitchen = Va a cocina
goes-bar = Va a barra
menu-noted = (nota)

bill-reprice = Cambiar el precio
bill-button = Cuenta
bill-title = Cuenta mesa { $name }
bill-mode-equal = Partes iguales
bill-mode-items = Por artículos
bill-left = Falta por pagar
bill-no-receipt = Lola no emite tiques ni facturas.
bill-people = Personas
bill-people-less = Una persona menos
bill-people-more = Una persona más
bill-per-person = por persona, exacto
bill-uneven = { $first ->
    [one] 1 paga { $amount }
   *[other] { $first } pagan { $amount }
} y { $second ->
    [one] 1 paga { $rest }
   *[other] { $second } pagan { $rest }
}
bill-items-paid = Ya pagado por artículos: { $amount }. Se divide el resto.
bill-tap-paid = Toca quien ya ha pagado
bill-person = Persona { $number }
bill-paid = Pagado
bill-tap-items = Toca lo que paga la persona { $number }
bill-units-left = { $count ->
    [one] 1 pendiente
   *[other] { $count } pendientes
    }
bill-parts-left = { $count ->
    [one] 1 parte pendiente
   *[other] { $count } partes pendientes
    }
bill-picked = { $taken } de { $left }
bill-picked-parts = { $taken } de { $count ->
    [one] 1 parte
   *[other] { $count } partes
}
bill-share = Compartir
bill-share-of = Compartir { $name }
bill-between = Entre { $number }
bill-charge-next = Cobrado { $amount }, siguiente
bill-choose = Elige qué paga
bill-only-equal = Lo que falta solo se puede cobrar a partes iguales.
bill-close = Cerrar la mesa
bill-close-ask = ¿Cerrar la mesa { $name }?
bill-unserved = Aún falta servir: { $items }.
bill-unsent = Hay artículos a medias que no se han enviado.
order-table-changed = Esta mesa se ha cerrado desde que empezaste esta comanda.
order-send-anyway = Enviar igualmente
order-discard = Descartar
bill-close-yes = Sí, cerrar
bill-closed-undo = Deshacer: mesa { $name } cerrada
bill-was-closed = Esta mesa ya está cerrada.
bill-split-ask = { $name }: ¿entre cuántos?
bill-split-more = Más personas, escribir el número
bill-split-how-many = ¿Cuántas personas?
bill-split-none = No compartir
bill-unpriced-title = Falta un precio para poder cobrar
bill-unpriced-hint = Pon 0 si invita la casa.
bill-special = Pedido especial
bill-special-each = Especial, precio de cada uno
bill-continue = Continuar a la cuenta
bill-already-paid = Ya cobrada.
bill-changed = La cuenta ha cambiado. Vuelve a mirarla.
bill-price-covered = Lo que ya se ha cobrado pasa de este precio. Para cambiarlo, deshaz antes un pago.
bill-payments = Cobros
bill-equal-part = Parte de una división entre { $number }

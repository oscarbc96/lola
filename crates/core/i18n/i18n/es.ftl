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

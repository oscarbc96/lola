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

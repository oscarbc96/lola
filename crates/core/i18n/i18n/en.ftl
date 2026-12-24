# unused-ok: time-just-now time-minutes-ago time-hours-ago time-days-ago
# (the relative-time ids are chosen at run time in src/format.rs)
time-just-now = just now
time-minutes-ago =
    { $count ->
        [one] { $count } minute ago
       *[other] { $count } minutes ago
    }
time-hours-ago =
    { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
time-days-ago =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }

# unused-ok: money table-free table-busy table-draft table-ready
# unused-ok: table-sending table-unsent banner-offline banner-wrong-server banner-unlinked
# unused-ok: banner-kitchen banner-bar tables-title table-title zone-inside
# unused-ok: zone-terrace zone-bar zone-free section-now course-first
# unused-ok: course-starters course-mains course-extra course-desserts table-empty
# unused-ok: order-unsent back undo loading pair-title
# unused-ok: pair-help pair-address pair-code pair-name pair-button
# unused-ok: pair-bad-code pair-wrong-server pair-unreachable pair-refused pair-failed
# unused-ok: error-offline error-unsupported-version error-bad-frame
# unused-ok: error-not-authenticated error-bad-credentials error-bad-pairing-code
# unused-ok: error-unlinked error-wrong-pin error-no-pin
# unused-ok: error-invalid-pin error-too-many-attempts error-no-shift
# unused-ok: error-no-admin-session error-forbidden error-storage-full
# unused-ok: error-internal
# (the app and the bridge choose these at run time)
money = €{ $amount }
table-free = Free
table-busy = Busy
table-draft = Half done
table-ready = Ready to serve
table-sending = Sending
table-unsent = Not sent
banner-offline = No wifi. Carry on: everything will be sent when it is back.
banner-wrong-server = This is not the linked server.
banner-unlinked = Administration unlinked this device.
banner-kitchen = The kitchen is not connected: tell them in person.
banner-bar = The bar is not connected: tell them in person.
tables-title = Tables
table-title = Table { $name }
zone-inside = Inside
zone-terrace = Terrace
zone-bar = Bar
zone-free =
    { $count ->
        [one] { $count } free
       *[other] { $count } free
    }
section-now = Now
course-first = First
course-starters = Starters
course-mains = Mains
course-extra = Extra
course-desserts = Desserts
table-empty = No orders.
order-unsent = Order not sent. The kitchen does not see it yet. It will be sent when the wifi is back.
back = Back
undo = Undo
loading = Loading…
pair-title = Link this device
pair-help = Join the wifi of the venue and type the address and the code.
pair-address = Server address
pair-code = Code
pair-name = Device name
pair-button = Link
pair-bad-code = The code is not valid.
pair-wrong-server = It is another server.
pair-unreachable = There is no server at that address.
pair-refused = The server did not accept the code.
pair-failed = Could not link.
error-offline = The connection was lost before the answer.
error-unsupported-version = The app and the server have versions that do not work together.
error-bad-frame = The server did not understand the request.
error-not-authenticated = The device has not identified itself yet. Try again.
error-bad-credentials = The server does not recognise this device.
error-bad-pairing-code = The code is not valid.
error-unlinked = Administration unlinked this device.
error-wrong-pin = Wrong PIN.
error-no-pin = No PIN has been set yet.
error-invalid-pin = A PIN is 4 to 8 digits.
error-too-many-attempts = Too many wrong PINs. Wait a few minutes.
error-no-shift = Start your shift first.
error-no-admin-session = Enter the administration PIN again.
error-forbidden = This device is not allowed to do that.
error-storage-full = The server could not save it: it did not happen.
error-internal = The server had a problem.

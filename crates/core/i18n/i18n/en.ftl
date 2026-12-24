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
# unused-ok: station-kitchen station-bar station-summary
# unused-ok: station-minutes station-who-terrace station-taken-at
# unused-ok: station-now station-later station-later-mixed
# unused-ok: station-preparing station-ready station-finish
# unused-ok: station-ready-title station-waiting-title
# unused-ok: station-not-yet station-just-now station-seen
# unused-ok: station-contains station-traces station-unreviewed
# unused-ok: station-removed station-moved station-changed
# unused-ok: station-cancelled station-undone station-allergies
# unused-ok: station-marched station-cancelled-banner station-seen-cancelled
# unused-ok: bar-no-table
# unused-ok: station-merged station-skipped allergies-bar
# unused-ok: allergen-gluten allergen-crustaceans allergen-eggs
# unused-ok: allergen-fish allergen-peanuts allergen-soybeans
# unused-ok: allergen-milk allergen-nuts allergen-celery
# unused-ok: allergen-mustard allergen-sesame allergen-sulphites
# unused-ok: allergen-lupin allergen-molluscs pending-title
# unused-ok: pending-preparing pending-serve pending-part
# unused-ok: pending-served pending-bill pending-charge
# unused-ok: pending-unserved pending-unpriced pending-offline
# unused-ok: pending-undo bar-order bar-send sold-out sold-out-add
# unused-ok: sold-out-title sold-out-ask sold-out-stops
# unused-ok: sold-out-still sold-out-now sold-out-some
# unused-ok: sold-out-how-many sold-out-save sold-out-none
# unused-ok: sold-out-restock sold-out-gone sold-out-left close
# unused-ok: done search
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
station-kitchen = Kitchen
station-bar = Bar
station-summary =
    { $count ->
        [one] { $count } order to prepare, oldest first
       *[other] { $count } orders to prepare, oldest first
    }
station-minutes = { $count } min
station-who-terrace = { $name }, terrace
station-taken-at = Taken at { $time }
station-now = Now: { $course }
station-later = Later: { $course }. Do not prepare
station-later-mixed = Later. Do not prepare
station-preparing = Preparing
station-ready = Ready
station-finish = All prepared
station-ready-title = Prepared, to be taken
station-waiting-title = Waiting for the waiter to march
station-not-yet = Not ready yet
station-just-now = Now
station-seen = Seen
station-marched =
    { $course ->
        [first] First course marched
        [starters] Starters marched
        [mains] Mains marched
        [desserts] Desserts marched
       *[extra] Extra marched
    }
station-cancelled-banner = Dish cancelled
station-seen-cancelled = Seen, cancelled
bar-no-table = There is no bar table. Administration has to add it.
station-contains = Contains { $names }
station-traces = Traces of { $names }
station-unreviewed = Allergens not reviewed
station-removed = No { $name }
station-moved = { $table }: { $name } moves from { $from } to { $to }
station-changed = { $table }: { $name } changes group
station-cancelled = { $table }: cancelled, { $name }
station-undone = { $table }: waiting again, { $name }
station-allergies = { $table }: allergy added, { $names }
station-merged = { $table }: orders merged
station-skipped = { $table }: some lines did not go in
allergies-bar = Allergy: { $names }
allergen-gluten = Gluten
allergen-crustaceans = Crustaceans
allergen-eggs = Eggs
allergen-fish = Fish
allergen-peanuts = Peanuts
allergen-soybeans = Soybeans
allergen-milk = Milk
allergen-nuts = Nuts
allergen-celery = Celery
allergen-mustard = Mustard
allergen-sesame = Sesame
allergen-sulphites = Sulphites
allergen-lupin = Lupin
allergen-molluscs = Molluscs
pending-title = To be charged
pending-preparing = Preparing drinks
pending-serve = Drinks to take
pending-part = Partly paid
pending-served = All prepared
pending-bill = { $table }. Total { $total }, already paid { $paid }
pending-charge = { $amount } charged, close
pending-unserved = Some things were not taken yet. Close anyway?
pending-unpriced = A price is missing: set it before charging.
pending-offline = Charging needs the connection.
pending-undo = Undo: { $table } charged
bar-order = Order for the bar
bar-send = Send
sold-out = Sold out
sold-out-add = Mark an article as sold out
sold-out-title = What has run out?
sold-out-ask = { $name }: has it run out?
sold-out-stops = No waiter can order more until you restock it.
sold-out-still =
    { $count ->
        [one] Careful: you still have to make some for table { $tables }.
       *[other] Careful: you still have to make some for tables { $tables }.
    }
sold-out-now = It has run out
sold-out-some = Or some are still left
sold-out-how-many = How many?
sold-out-save = Save
sold-out-none = No article with that name.
sold-out-restock = Restock
sold-out-gone = Sold out. Tap to restock
sold-out-left =
    { $count ->
        [one] { $count } left
       *[other] { $count } left
    }
close = Close
done = Done
search = Search

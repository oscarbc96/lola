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
# unused-ok: send review review-count review-title review-add add add-priced remove-one add-one
# unused-ok: close save done next menu-tab note-hint notes required missing-choice without
# unused-ok: remove-hint hint-choose hint-options sold-out available-again left
# unused-ok: search search-hint search-empty special special-what special-price
# unused-ok: special-bad-price station-kitchen station-bar allergies allergies-title
# unused-ok: allergies-bar allergies-change allergies-none clash-contains clash-traces
# unused-ok: clash-unknown allergen-gluten allergen-crustaceans allergen-eggs allergen-fish
# unused-ok: allergen-peanuts allergen-soybeans allergen-milk allergen-nuts allergen-celery
# unused-ok: allergen-mustard allergen-sesame allergen-sulphites allergen-lupin
# unused-ok: allergen-molluscs menu-diner menu-diner-add menu-same menu-choose menu-half
# unused-ok: menu-full menu-starter menu-main menu-dessert menu-drink repeat-round edit-round
# unused-ok: move-table move-to move-none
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
send = Send
review = Review
review-count = Review { $count }
review-title = Order, table { $name }
review-add = Add more items
add = Add
add-priced = Add { $price }
remove-one = Remove one
add-one = Add one
close = Close
save = Save
done = Done
next = Next
menu-tab = Menu
note-hint = Note for the kitchen
notes = Notes
required = Required
missing-choice = Choose: { $name }
without = No { $name }
remove-hint = Tap to remove
hint-choose = choose
hint-options = options
sold-out = Sold out
available-again = Available again
left = { $count } left
search = Search
search-hint = Two letters are enough
search-empty = Nothing found
special = Special order
special-what = What do they want?
special-price = Price (€), or asked when paying
special-bad-price = That price is not valid.
station-kitchen = Kitchen
station-bar = Bar
allergies = Allergies
allergies-title = Allergies, table { $name }
allergies-bar = Allergy: { $names }
allergies-change = Change
allergies-none = No allergy
clash-contains = Has allergen
clash-traces = Traces
clash-unknown = Allergens missing
allergen-gluten = Gluten
allergen-crustaceans = Crustaceans
allergen-eggs = Eggs
allergen-fish = Fish
allergen-peanuts = Peanuts
allergen-soybeans = Soy
allergen-milk = Milk
allergen-nuts = Nuts
allergen-celery = Celery
allergen-mustard = Mustard
allergen-sesame = Sesame
allergen-sulphites = Sulphites
allergen-lupin = Lupin
allergen-molluscs = Molluscs
menu-diner = Person { $number }
menu-diner-add = One more person
menu-same = Same as { $number }
menu-choose = Choose the dishes
menu-half = Half menu
menu-full = Menu
menu-starter = Starters
menu-main = Mains
menu-dessert = Desserts
menu-drink = Drink
repeat-round = Repeat round
edit-round = Edit
move-table = Move table
move-to = Table { $name }
move-none = There is no free table.

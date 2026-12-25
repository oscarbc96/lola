# unused-ok: move-gone send-now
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
# unused-ok: banner-kitchen banner-bar banner-refused tables-title table-title zone-inside
# unused-ok: zone-terrace zone-bar zone-free section-now course-first
# unused-ok: course-starters course-mains course-extra course-desserts table-empty
# unused-ok: order-unsent back undo loading
# unused-ok: pair-address pair-code
# unused-ok: pair-bad-code pair-wrong-server pair-unreachable pair-refused pair-failed
# unused-ok: error-offline error-unsupported-version error-bad-frame
# unused-ok: error-not-authenticated error-bad-credentials error-bad-pairing-code
# unused-ok: error-unlinked error-wrong-pin error-no-pin
# unused-ok: error-invalid-pin error-too-many-attempts error-no-shift
# unused-ok: error-no-admin-session error-forbidden error-storage-full
# unused-ok: error-internal
# unused-ok: send review review-count review-title review-add add add-priced remove-one add-one
# unused-ok: close save done next menu-tab note-hint notes missing-choice without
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
# unused-ok: banner-allergies-refused banner-move-refused allergens-contains allergens-none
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
# unused-ok: allergies-note allergies-note-hint station-allergy-note station-allergy-note-gone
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
banner-refused = Table { $name }: the order was refused. It was not sent, check it.
banner-allergies-refused = Table { $name }: the allergy change was refused. This phone keeps them: check them.
banner-move-refused = Table { $name }: it could not be moved to table { $to }. It is still at { $name }.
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
section-now = Drinks
course-first = First
course-starters = Starters
course-mains = Mains
course-extra = Extra course
course-desserts = Desserts
table-empty = No orders.
order-unsent = Order not sent. The kitchen does not see it yet. It will be sent when the wifi is back.
back = Back
undo = Undo
loading = Loading…
pair-address = Server address
pair-code = Code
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
review-title = Check table { $name }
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
missing-choice = Choose: { $name }
without = No { $name }
remove-hint = Comes with (tap to remove)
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
allergies-note = Who or what else
allergies-note-hint = E.g. menu 2, very serious
allergens-contains = Allergens
allergens-none = Allergens: none
clash-contains = Has allergen
clash-traces = Traces
clash-unknown = Allergens missing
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
        [first] First marched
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
station-allergy-note = { $table }: allergy note, { $note }
station-allergy-note-gone = { $table }: allergy note removed
station-merged = { $table }: orders merged
station-skipped = { $table }: some lines did not go in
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

# unused-ok: pair-no-address pair-code-expired scan-title scan-help
# unused-ok: scan-camera scan-type code-title code-help key-erase setup-title
# unused-ok: setup-ready setup-wifi setup-own-wifi setup-server
# unused-ok: setup-server-detail setup-data setup-data-detail setup-role
# unused-ok: setup-start permission-title permission-help permission-button
# unused-ok: permission-denied permission-revoked permission-settings
# unused-ok: permission-later wifi-help wifi-join wifi-typed-help
# unused-ok: wifi-password wifi-open wifi-joined wifi-refused wifi-failed
# unused-ok: role-title role-help role-waiter role-waiter-detail role-kitchen
# unused-ok: role-kitchen-detail role-bar role-bar-detail role-admin
# unused-ok: role-admin-detail role-now role-with-pin admin-pin-title
# unused-ok: admin-pin-help pin-enter who-title who-change-role who-change
# unused-ok: who-empty who-pin link-title link-role link-help link-no-camera
# unused-ok: link-warning link-new refused-offline refused-queue
# unused-ok: refused-other shift-channel shift-on ready-title ready-line
# (linking, the role and the shift: the app chooses these at run time)
pair-no-address = Type the address of the server.
pair-code-expired = The code is not valid or has expired. Ask for another one.
scan-title = Link this device
scan-help = Scan the QR of Administration. It joins the wifi and sets everything up. If Android asks about the wifi, accept.
scan-camera = Scanning needs the camera. Allow it or type the code.
scan-type = Type the code
code-title = Type the code
code-help = Join the wifi of the venue first. The address and the code are under the QR.
key-erase = Erase
setup-title = Setting up
setup-ready = All ready
setup-wifi = Wifi
setup-own-wifi = The one the device is on
setup-server = Server
setup-server-detail = The one of the venue
setup-data = Data
setup-data-detail = Dishes, menu and tables
setup-role = Role
setup-start = Start
permission-title = The local network needs permission
permission-help = Lola talks to the server of the venue over the wifi, without internet. Android calls it "nearby devices". Without this permission it cannot send orders.
permission-button = Allow
permission-denied = It cannot connect without the permission. If Android no longer asks, allow it in Settings.
permission-revoked = The permission was taken away and Lola lost the server. Allow it again.
permission-settings = Open Settings
permission-later = Go on without a connection
wifi-help = Android will ask whether to save the wifi of the venue. Accept.
wifi-join = Join the wifi
wifi-typed-help = Open the wifi, choose this network and type the password. Then come back here.
wifi-password = Password
wifi-open = Open the wifi
wifi-joined = I am connected
wifi-refused = It cannot link without the wifi of the venue. Try again and accept.
wifi-failed = Android could not save the wifi. Join it from Settings and come back.
role-title = Change role
role-help = Linked to { $address } over the wifi of the venue. Tap a role to open its screen.
role-waiter = Waiter
role-waiter-detail = Tables, orders and bills
role-kitchen = Kitchen
role-kitchen-detail = Dishes to prepare
role-bar = Bar
role-bar-detail = Drinks and tables to charge
role-admin = Administration
role-admin-detail = Dishes, menu, team and devices
role-now = Now
role-with-pin = With PIN
admin-pin-title = Manager PIN
admin-pin-help = It opens Administration.
pin-enter = Enter
who-title = Who are you?
who-change-role = Change role
who-change = Change waiter
who-empty = There is nobody in the team yet. Add them from Administration.
who-pin = Your PIN
link-title = Link a device
link-role = What the new device is for
link-help = Open Lola on the new device and scan. It joins the wifi and sets itself up.
link-no-camera = Without a camera
link-warning = The code lasts 10 minutes and links one device. The QR carries the wifi password: show it only to your team.
link-new = New code
refused-offline = This needs the server. Try again when the wifi is back.
refused-queue = There are things still to be sent. Wait for them.
refused-other = This cannot be done now.
shift-channel = Shift on
shift-on = Shift of { $name }
ready-title = Ready to serve
ready-line = { $name }, table { $table }
# unused-ok: update-notice update-install update-downloading update-failed
# unused-ok: update-storage update-permission update-permission-open update-later
# unused-ok: section-empty-tag section-next section-wait section-out section-unsent
# unused-ok: section-served section-at-kitchen section-at-bar section-flip-hold section-flip-send
# unused-ok: section-numbered section-empty section-remove section-new section-new-drop
# unused-ok: torns-per torns-junt move-grip move-when move-new
# unused-ok: move-now move-info-waiting move-info-unsent move-info-bar move-info-kitchen
# unused-ok: line-change line-serve line-preparing line-ready line-served
# unused-ok: menu-persons march march-undo march-name-first march-name-starters
# unused-ok: march-name-mains march-name-extra march-name-desserts cancel-one cancel-one-of
# unused-ok: cancel-all cancel-ask cancel-preparing cancel-preparing-bar cancel-ready
# unused-ok: cancel-back cancel-yes hold-ask hold-yes serve-title
# unused-ok: serve-banner serve-table serve-kitchen serve-bar serve-done
# unused-ok: serve-done-at serve-all-done serve-undo
# unused-ok: goes-kitchen goes-bar note-label note-example special-example special-price-example menu-noted
update-notice = A new version is available
update-install = Update
update-downloading = Downloading…
update-failed = Could not download it. Try again.
update-storage = Could not save it. Free some space on the phone.
update-permission = To update, Android has to let Lola install apps. Turn it on in the settings and come back: Android will ask you to confirm.
update-permission-open = Open settings
update-later = Not now
section-empty-tag = Empty
section-next = Next
section-wait = On hold
section-out = Goes now
section-unsent = Not sent
section-served = Served
section-at-kitchen = In the kitchen
section-at-bar = At the bar
section-flip-hold = { $section }: goes now. Tap to hold it
section-flip-send = { $section }: on hold. Tap to send it now
section-numbered = { $section } { $number }
section-empty = Drag dishes or drinks here
section-remove = Remove { $section }
section-new = + New section
section-new-drop = Drop here: new section
torns-per = By course
torns-junt = All at once
move-grip = Move { $name } to another section
move-gone = { $section }: already gone
send-now = Send it now
move-when = When does it go?
move-new = New section
move-now = Now, with the drinks
move-info-waiting = On hold: { $section }
move-info-unsent = Waiting to be sent
move-info-bar = Already at the bar
move-info-kitchen = Already in the kitchen
line-change = Change
line-serve = Served
line-preparing = Being made
line-ready = Ready
line-served = Served
menu-persons = Menu { $numbers }
march = Fire
march-undo = Undo: fire { $section }
march-name-first = first course
march-name-starters = starters
march-name-mains = mains
march-name-extra = extra course
march-name-desserts = desserts
cancel-one = Cancel
cancel-one-of = Cancel 1
cancel-all = Cancel all { $count }
cancel-ask = Cancel { $count } { $name }?
cancel-preparing = The kitchen is making it. They will be told, but it may be done already.
cancel-preparing-bar = The bar is making it. They will be told, but it may be done already.
cancel-ready = It is already made. They will be told not to send it out.
cancel-back = Back
cancel-yes = Yes, cancel
hold-ask = Put { $name } on hold?
hold-yes = Yes, hold it
serve-title = To serve
serve-banner = To serve: { $count ->
    [1] table
   *[other] tables
    } { $tables }
serve-table = Table { $name }
serve-kitchen = In the kitchen, { $minutes } min ago
serve-bar = At the bar
serve-done = Served
serve-done-at = Served at table { $name }
serve-all-done = All served.
serve-undo = Undo: table { $name } served
note-label = Note
note-example = E.g.: sauce on the side
special-example = Write it as you would tell the kitchen
special-price-example = 0.00
goes-kitchen = To the kitchen
goes-bar = To the bar
menu-noted = (note)

# unused-ok: bill-button bill-title bill-mode-equal bill-mode-items bill-left
# unused-ok: bill-no-receipt bill-people bill-people-less bill-people-more bill-per-person
# unused-ok: bill-uneven bill-items-paid bill-tap-paid bill-person bill-paid
# unused-ok: bill-tap-items bill-units-left bill-parts-left bill-picked bill-share
# unused-ok: bill-share-of bill-between bill-charge-next bill-choose bill-only-equal
# unused-ok: bill-close bill-close-ask bill-unserved bill-close-yes bill-closed-undo
# unused-ok: bill-was-closed bill-split-ask bill-split-more bill-split-how-many
# unused-ok: bill-split-none bill-unpriced-title bill-unpriced-hint bill-special
# unused-ok: bill-continue bill-already-paid bill-changed bill-payments bill-equal-part
bill-button = Bill
bill-title = Bill, table { $name }
bill-mode-equal = Equal parts
bill-mode-items = By item
bill-left = Left to pay { $amount }
bill-no-receipt = Lola issues no receipts or invoices.
bill-people = People
bill-people-less = One person fewer
bill-people-more = One person more
bill-per-person = per person, exact
bill-uneven = { $first } pay { $amount } and { $second } pay { $rest }
bill-items-paid = Already paid by item: { $amount }. The rest is split.
bill-tap-paid = Tap who has paid
bill-person = Person { $number }
bill-paid = Paid
bill-tap-items = Tap what person { $number } pays
bill-units-left = { $count } left
bill-parts-left = { $count ->
    [one] 1 part left
   *[other] { $count } parts left
    }
bill-picked = { $taken } of { $left }
bill-share = Share
bill-share-of = Share { $name }
bill-between = Between { $number }
bill-charge-next = Took { $amount }, next
bill-choose = Choose what they pay
bill-only-equal = What is left can only be charged in equal parts.
bill-close = Close the table
bill-close-ask = Close table { $name }?
bill-unserved = Still to serve: { $items }.
bill-close-yes = Yes, close
bill-closed-undo = Undo: table { $name } closed
bill-was-closed = This table is already closed.
bill-split-ask = { $name }: between how many?
bill-split-more = More people, type the number
bill-split-how-many = How many people?
bill-split-none = Do not share
bill-unpriced-title = A price is missing before charging
bill-unpriced-hint = Put 0 if it is on the house.
bill-special = Special order
bill-continue = Continue to the bill
bill-already-paid = Already paid.
bill-changed = The bill changed. Look again.
bill-payments = Payments
bill-equal-part = Part of a split between { $number }

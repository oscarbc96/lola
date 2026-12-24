//! Copies of the enums of the core. Every variant is matched by name, both ways,
//! so a new one in the core does not build until it is mapped here.

macro_rules! mirror {
    ($(#[$doc:meta])* $name:ident = $krate:ident::$of:ident { $($variant:ident),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
        pub enum $name {
            $($variant),+
        }

        impl From<$krate::$of> for $name {
            fn from(value: $krate::$of) -> Self {
                match value {
                    $($krate::$of::$variant => Self::$variant),+
                }
            }
        }

        impl From<$name> for $krate::$of {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => Self::$variant),+
                }
            }
        }
    };
}

mirror!(Station = domain::Station { Kitchen, Bar });
mirror!(
    Role = domain::Role {
        Waiter,
        Kitchen,
        Bar,
        Admin
    }
);
mirror!(
    TableKind = domain::TableKind {
        Inside,
        Terrace,
        Bar
    }
);
mirror!(
    Course = domain::Course {
        First,
        Starters,
        Mains,
        Extra,
        Desserts
    }
);
mirror!(
    UnitState = domain::UnitState {
        Waiting,
        ToPrepare,
        Preparing,
        Ready,
        Served,
        Cancelled,
    }
);
mirror!(
    Allergen = domain::Allergen {
        Gluten,
        Crustaceans,
        Eggs,
        Fish,
        Peanuts,
        Soybeans,
        Milk,
        Nuts,
        Celery,
        Mustard,
        Sesame,
        Sulphites,
        Lupin,
        Molluscs,
    }
);
mirror!(Presence = domain::Presence { Traces, Contains });
mirror!(
    MenuCourse = domain::MenuCourse {
        Starter,
        Main,
        Dessert,
        Drink
    }
);
mirror!(
    Clash = domain::Clash {
        None,
        Traces,
        Contains,
        Unknown
    }
);
mirror!(Release = domain::Release { First, Hold, All });
mirror!(SkipReason = domain::SkipReason { SoldOut, Removed });
mirror!(
    SendState = client::SendState {
        Sent,
        Sending,
        Unsent
    }
);
mirror!(
    LinkState = client::LinkState {
        Unpaired,
        Connecting,
        Online,
        Offline,
        WrongServer,
        Unlinked,
    }
);
mirror!(
    Topic = client::Topic {
        Tables,
        Orders,
        Menu,
        Station,
        Drafts,
        Connection,
        Session,
        Admin,
    }
);
mirror!(
    ErrorCode = protocol::ErrorCode {
        UnsupportedVersion,
        BadFrame,
        NotAuthenticated,
        BadCredentials,
        BadPairingCode,
        Unlinked,
        WrongPin,
        NoPin,
        InvalidPin,
        TooManyAttempts,
        NoShift,
        NoAdminSession,
        Forbidden,
        StorageFull,
        Internal,
    }
);

/// How much of an article is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Availability {
    Available,
    Left { count: u32 },
    SoldOut,
}

impl From<domain::Availability> for Availability {
    fn from(value: domain::Availability) -> Self {
        match value {
            domain::Availability::Available => Self::Available,
            domain::Availability::Left(count) => Self::Left { count },
            domain::Availability::SoldOut => Self::SoldOut,
        }
    }
}

impl From<Availability> for domain::Availability {
    fn from(value: Availability) -> Self {
        match value {
            Availability::Available => Self::Available,
            Availability::Left { count } => Self::Left(count),
            Availability::SoldOut => Self::SoldOut,
        }
    }
}

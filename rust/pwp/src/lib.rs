//! `pwp`: PowerPlay's mining service. The rules of a round, a win
//! and its weight are in `powerplay-core`; the round's program is made
//! by `powerplay-generator`; this is their binding to the chain.
//!
//! A ROUND IS OPENED by whoever wants to mine in a window nobody has
//! opened yet (`open`). The service makes the round's seed, makes the
//! round's program from it here on the chain, and installs the program
//! as the code of one of its own numbered sub-accounts.
//!
//! A WIN IS CHECKED BY AN ORDINARY CALL of that program, inside the
//! transaction of the account that claims it (`submit`): the sender pays
//! for the run as for any other action. The node has no part in it that
//! it does not have in every call (gofractally/psibase#3116).
//!
//! THE SUB-ACCOUNTS. Number 1 is the query service's, by the packages'
//! convention. A round's program is on number 2 if the round's window is
//! even and on 3 if it is odd: opening a round replaces the program of
//! two rounds before, and the round before it keeps its own, because a
//! round takes wins through the window after its own. Only this service
//! can install there: the code service asks the consent of the account a
//! sub-account belongs to, which this service gives for one hash, in
//! the same transaction (`setcode.authCode`). The hash is kept in the
//! round's row and compared with what is installed before a program's
//! answer is believed.
//!
//! WHAT IS PAID. A round's pot is fixed when it opens. When the round
//! can take no more wins, `credit` adds an account's share of the pot,
//! by the weight of its wins, to the ONE amount the service keeps for
//! the account (`Earned`), and moves no token; `claim` pays that amount
//! in one transfer. THE SERVICE PAYS FROM ITS OWN BALANCE and mints
//! nothing: what is earned and not claimed never exceeds what it holds
//! (`Owed`), and a share the balance does not cover is not credited
//! until it does.
//!
//! WHAT IS STORED. One row of state. A row a round, from its opening
//! until it is closed and every account's share of it is credited (a
//! round nobody won in goes when the round after the next is opened). A
//! row an account in a round, until credited. A row an account with
//! something earned and not claimed. Nothing of a round that is paid.
//! Of an account between rounds, ONE ROW A TOKEN IT WAS EVER PAID IN:
//! all it was paid of that token (`Paid`), which the account sees as its
//! lifetime earnings. That row stays.
#![allow(non_snake_case)]

#[cfg(test)]
mod tests;

#[psibase::service_tables]
pub mod tables {
    use powerplay_core::Hash;
    use psibase::AccountNumber;

    /// What a round opened from now on is paid in, and where the rounds
    /// have got to.
    #[table(name = "StateTable", index = 0)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct State {
        pub token: u32,
        pub pot: u64,
        /// The least difficulty: the first round is at it (one try in
        /// `2^least`), every later round's is set from the round before
        /// it, and none is easier than this. `setLeast` moves it.
        pub least: u8,
        /// The window of the newest round, and of the one opened before
        /// it. 0: none yet.
        pub newest: u32,
        pub before: u32,
    }
    impl State {
        #[primary_key]
        fn pk(&self) {}
    }

    /// A ROUND.
    #[table(name = "RoundTable", index = 1)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Round {
        #[primary_key]
        pub window: u32,
        pub seed: Hash,
        pub difficulty: u8,
        /// Hash of the raw module reproduced by browser miners.
        pub program: Hash,
        /// Hash of the exact stream approved by SetCode and installed on the node.
        pub stored_program: Hash,
        /// Fixed when the round opened.
        pub token: u32,
        pub pot: u64,
        /// The weight of every win taken, and their count.
        pub weight: u64,
        pub wins: u32,
        /// Of them, taken in the round's own window: what the next
        /// round's difficulty is set by.
        pub early: u32,
        /// The smallest digest of a win so far, and whose. All ones and
        /// no account before the first win.
        pub best: Hash,
        pub finder: AccountNumber,
        /// The accounts with wins not yet credited.
        pub holders: u32,
    }

    /// WHAT AN ACCOUNT HOLDS IN A ROUND.
    #[table(name = "HeldTable", index = 2)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Held {
        pub window: u32,
        pub account: AccountNumber,
        pub weight: u64,
        /// The least nonce its next win may have: one more than its
        /// last. So no win is paid twice.
        pub next: u64,
    }
    impl Held {
        #[primary_key]
        fn pk(&self) -> (u32, AccountNumber) {
            (self.window, self.account)
        }
        /// An account's rounds, oldest first: what it has to credit.
        #[secondary_key(1)]
        fn by_account(&self) -> (AccountNumber, u32) {
            (self.account, self.window)
        }
    }

    /// WHAT AN ACCOUNT HAS EARNED AND NOT CLAIMED. No row at nothing.
    #[table(name = "EarnedTable", index = 3)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Earned {
        #[primary_key]
        pub account: AccountNumber,
        pub token: u32,
        /// In the token's smallest units. Never 0.
        pub amount: u64,
    }

    /// THE SUM OF EVERY ACCOUNT'S `Earned` IN ONE TOKEN: what the service
    /// owes of it. No row at 0.
    #[table(name = "OwedTable", index = 4)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Owed {
        #[primary_key]
        pub token: u32,
        pub amount: u64,
    }

    /// ALL AN ACCOUNT HAS EVER BEEN PAID OF ONE TOKEN: its lifetime
    /// earnings as far as they are paid out. No row before its first
    /// payment; the row stays.
    #[table(name = "PaidTable", index = 5)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Paid {
        pub account: AccountNumber,
        pub token: u32,
        /// In the token's smallest units.
        pub amount: u64,
    }
    impl Paid {
        #[primary_key]
        fn pk(&self) -> (AccountNumber, u32) {
            (self.account, self.token)
        }
    }
    /// The service calling PWP owns the scope. A pool with positive
    /// unassigned weight holds one place in the round until awardWork.
    /// The challenge list is bounded and only needed while proofs can arrive.
    #[table(name = "AppWorkTable", index = 6)]
    #[derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct AppWork {
        pub app: AccountNumber,
        pub scope: Hash,
        pub window: u32,
        pub weight: u64,
        pub awarded: bool,
        pub spent: Vec<Hash>,
    }
    impl AppWork {
        #[primary_key]
        fn pk(&self) -> (AccountNumber, Hash, u32) {
            (self.app, self.scope, self.window)
        }
    }
}

/// What `credit` says, and `collect` where nothing can be paid, when the
/// service does not hold a share on top of all that is earned and not
/// yet claimed.
pub const NOT_FILLED: &str =
    "the pot does not hold this share: it is credited once the pot is filled";

/// The sub-account a round's program is installed on.
pub fn program_account(service: psibase::AccountNumber, window: u32) -> psibase::AccountNumber {
    service.with_subaccount(psibase::Subaccount(2 + (window & 1) as u8))
}

/// The application ticket has the ordinary 41 byte format. Its first
/// 32 bytes bind a fixed-width application identity, scope and challenge.
/// The program itself is always generated from the native round seed.
pub fn app_ticket_seed(
    seed: &[u8; 32],
    app: psibase::AccountNumber,
    scope: &[u8; 32],
    challenge: &[u8; 32],
) -> [u8; 32] {
    let mut bytes = b"powerplay/app-ticket/v1\0".to_vec();
    bytes.extend_from_slice(seed);
    bytes.extend_from_slice(&app.value.to_le_bytes());
    bytes.extend_from_slice(scope);
    bytes.extend_from_slice(challenge);
    psibase::sha256(&bytes).0
}

#[psibase::service(
    name = "pwp",
    tables = "tables",
    ui_events = "powerplay_core::ui::PowerPlayUi"
)]
pub mod service {
    use crate::tables::*;
    use crate::{app_ticket_seed, program_account, NOT_FILLED};
    use powerplay_core::ui::PowerPlayUi;
    use powerplay_core::{
        adjust, closed, round_seed, share, takes, weight, window_of, Hash, Ticket, MAX_BATCH,
        MAX_COLLECT, MAX_DIFFICULTY, MIN_DIFFICULTY,
    };
    use powerplay_generator::{generate, INPUT_BYTES, OUTPUT_BYTES};
    use psibase::services::setcode::Wrapper as SetCode;
    use tokens_service::{Address, Wrapper as Tokens};
    use psibase::*;

    fn require(holds: bool, otherwise: &str) {
        if !holds {
            abort_message(otherwise);
        }
    }

    fn state() -> State {
        match StateTable::read().get_index_pk().get(&()) {
            Some(state) => state,
            None => abort_message("mining has not been started"),
        }
    }

    struct Now {
        /// The window of the block being made.
        window: u32,
        chain: Hash,
        /// The id of the block before it.
        head: Hash,
    }

    fn now() -> Now {
        let native = KvHandle::new(DbId::Native, &[], KvMode::Read);
        let status = kv_get::<StatusRow, _>(&native, &status_key())
            .unwrap()
            .unwrap();
        Now {
            window: window_of(status.current.time.ticks()),
            chain: status.chainId.0,
            head: status.head.map_or([0; 32], |head| head.blockId.0),
        }
    }

    /// The hash of the code an account runs. All zeros: none.
    fn installed(account: AccountNumber) -> Hash {
        let native = KvHandle::new(DbId::Native, &[], KvMode::Read);
        kv_get::<CodeRow, _>(&native, &code_key(account))
            .unwrap()
            .map_or([0; 32], |row| row.codeHash.0)
    }

    fn begin(token: u32, pot: u64, difficulty: u8) {
        require(
            (MIN_DIFFICULTY..=MAX_DIFFICULTY).contains(&difficulty),
            "a difficulty is 4 to 64",
        );
        StateTable::new()
            .put(&State {
                token,
                pot,
                least: difficulty,
                newest: 0,
                before: 0,
            })
            .unwrap();
        PowerPlayUi::Pot { token, pot }.emit_public();
    }

    /// STARTS MINING: a round shares `pot` of `token` (its smallest
    /// units), paid from this account's balance, which is to accept
    /// deposits of the token itself; the first round is of `difficulty`,
    /// and no later round is easier (`setLeast` changes that).
    /// Only this account, once.
    ///
    /// Emits `Pot` (public).
    ///
    /// Refused: "only the service's own account starts mining"; "mining
    /// has been started"; "a difficulty is 4 to 64".
    #[action]
    fn start(token: u32, pot: u64, difficulty: u8) {
        require(
            get_sender() == get_service(),
            "only the service's own account starts mining",
        );
        require(
            StateTable::new().get_index_pk().get(&()).is_none(),
            "mining has been started",
        );
        begin(token, pot, difficulty);
    }

    /// STARTS MINING IN THE TOKEN THE NETWORK BILLS IN, as `start`, and
    /// has this account accept deposits of it. Answers whether it
    /// started anything: it does nothing, with no error, where mining
    /// has been started, where nobody bills on the network, or where
    /// the account that bills names no token yet, so it is safe in a
    /// package's postinstall and postboot both.
    ///
    /// Who bills is asked of `transact` (`getBillingService`; the null
    /// account: nobody), and the token of that account, by the resource
    /// service's interface: no billing account is named here.
    ///
    /// Emits `Pot` (public) where it started.
    #[action]
    fn startFaucet(pot: u64, difficulty: u8) -> bool {
        use psibase::services::tokens::STATE_ACCEPT;
        use psibase::services::transact::Wrapper as Transact;
        use psibase::services::virtual_server::Wrapper as Billing;
        require(
            get_sender() == get_service(),
            "only the service's own account starts mining",
        );
        if StateTable::new().get_index_pk().get(&()).is_some() {
            return false;
        }
        let bills = Transact::call().getBillingService();
        if bills.value == 0 {
            return false;
        }
        let Some(token) = Billing::call_to(bills).get_billing_token() else {
            return false;
        };
        Tokens::call().accept(token);
        Tokens::call().setState(token, STATE_ACCEPT);
        begin(token, pot, difficulty);
        true
    }

    /// SETS THE LEAST DIFFICULTY OF A ROUND OPENED FROM NOW ON: no such
    /// round is easier than one try in `2^difficulty`, however few are
    /// mining. Only this account. A round already open keeps its own.
    ///
    /// Why there is a least: with few miners, or one who comes and goes,
    /// the rule that sets a round's difficulty sinks until every spin of
    /// one browser wins a full batch, and a win is to be an occasional
    /// find. 14 is where one ordinary browser, spinning without a pause,
    /// wins about once in 15 seconds.
    ///
    /// Emits nothing: no query says the least, and a round says its own
    /// difficulty when it opens (`Round`).
    ///
    /// Refused: "only the service's own account sets the least
    /// difficulty"; "a difficulty is 4 to 64"; "mining has not been
    /// started".
    #[action]
    fn setLeast(difficulty: u8) {
        require(
            get_sender() == get_service(),
            "only the service's own account sets the least difficulty",
        );
        require(
            (MIN_DIFFICULTY..=MAX_DIFFICULTY).contains(&difficulty),
            "a difficulty is 4 to 64",
        );
        let mut state = state();
        state.least = difficulty;
        StateTable::new().put(&state).unwrap();
    }

    /// SETS WHAT A ROUND OPENED FROM NOW ON SHARES. Only this account. A
    /// round already open keeps the pot it opened with.
    ///
    /// Emits `Pot` (public).
    ///
    /// Refused: "only the service's own account sets the pot"; "mining
    /// has not been started".
    #[action]
    fn setPot(token: u32, pot: u64) {
        require(
            get_sender() == get_service(),
            "only the service's own account sets the pot",
        );
        let mut state = state();
        state.token = token;
        state.pot = pot;
        StateTable::new().put(&state).unwrap();
        PowerPlayUi::Pot { token, pot }.emit_public();
    }

    /// OPENS THE ROUND OF THE WINDOW OF THE BLOCK BEING MADE, if nobody
    /// has: its seed, its difficulty, its program, installed. Anybody;
    /// whoever sends it pays for making and installing the program.
    /// Answers the window. Where the round is open already it does
    /// nothing, so two miners who both ask do not have one refused.
    ///
    /// Emits `Gone` for a round it removes, then `Round` (both public).
    ///
    /// Refused: "mining has not been started".
    #[action]
    fn open() -> u32 {
        let mut state = state();
        let now = now();
        if state.newest >= now.window {
            return state.newest;
        }
        let rounds = RoundTable::new();
        let (difficulty, parent) = match rounds.get_index_pk().get(&state.newest) {
            Some(prior) => (
                adjust(
                    prior.difficulty,
                    prior.early,
                    now.window - prior.window - 1,
                    state.least,
                ),
                prior.best,
            ),
            None => (state.least, [0xff; 32]),
        };
        // The round opened before the newest is closed by now. If nobody
        // holds anything in it, nothing will ever credit it away.
        if let Some(old) = rounds.get_index_pk().get(&state.before) {
            if old.holders == 0 {
                rounds.remove(&old);
                PowerPlayUi::Gone { window: old.window }.emit_public();
            }
        }
        let seed = round_seed(&now.chain, now.window, &now.head, &parent);
        let code = generate(&seed);
        let program = sha256(&code).0;
        let account = program_account(get_service(), now.window);
        let stored = psibase::code_not_compressed(&code);
        let stored_program = sha256(&stored).0;
        SetCode::call().authCode(account, stored_program.into(), 0, 0);
        SetCode::call().setCode(account, 0, 0, code.len() as u32, stored);
        rounds
            .put(&Round {
                window: now.window,
                seed,
                difficulty,
                program,
                stored_program,
                token: state.token,
                pot: state.pot,
                weight: 0,
                wins: 0,
                early: 0,
                best: [0xff; 32],
                finder: AccountNumber::new(0),
                holders: 0,
            })
            .unwrap();
        state.before = state.newest;
        state.newest = now.window;
        StateTable::new().put(&state).unwrap();
        PowerPlayUi::Round {
            window: now.window,
            seed,
            difficulty,
            program,
            token: state.token,
            pot: state.pot,
        }
        .emit_public();
        now.window
    }

    /// THE SENDER'S WINS IN A ROUND: 1 to 16 nonces, each larger than
    /// the one before it and than every nonce the sender has won with in
    /// the round. The round's program is run for each, which the sender
    /// pays for; every one must be a win. Answers the weight added.
    ///
    /// Emits `Held` (to the sender) and `Total` (public).
    ///
    /// Refused: "1 to 16 wins an action"; "no such round"; "the round
    /// takes no more wins"; "a nonce must be above the one before it";
    /// "the round's program is not installed"; "the round's program did
    /// not answer"; "not a win".
    #[action]
    fn submit(window: u32, nonces: Vec<u64>) -> u64 {
        let sender = get_sender();
        require(
            !nonces.is_empty() && nonces.len() <= MAX_BATCH,
            "1 to 16 wins an action",
        );
        let now = now();
        let rounds = RoundTable::new();
        let Some(mut round) = rounds.get_index_pk().get(&window) else {
            abort_message("no such round");
        };
        require(takes(window, now.window), "the round takes no more wins");
        let table = HeldTable::new();
        let held = table.get_index_pk().get(&(window, sender));
        if held.is_none() {
            round.holders += 1;
        }
        let mut held = held.unwrap_or(Held {
            window,
            account: sender,
            weight: 0,
            next: 0,
        });
        let ticket = Ticket {
            seed: round.seed,
            difficulty: round.difficulty,
            owner: sender.value,
        };
        let mut inputs = Vec::with_capacity(nonces.len() * INPUT_BYTES);
        for nonce in &nonces {
            // The largest number is no nonce: there is none above it.
            require(
                *nonce >= held.next && *nonce != u64::MAX,
                "a nonce must be above the one before it",
            );
            held.next = nonce + 1;
            inputs.extend_from_slice(&ticket.input(*nonce).to_le_bytes());
        }

        let answer = run_program(&round, &inputs, nonces.len());
        let mut gained = 0;
        for (nonce, words) in nonces.iter().zip(answer.chunks_exact(OUTPUT_BYTES)) {
            let low = u64::from_le_bytes(words[..8].try_into().unwrap());
            let high = u64::from_le_bytes(words[8..].try_into().unwrap());
            let digest = ticket.digest(*nonce, low, high);
            let won = weight(&digest, round.difficulty);
            require(won != 0, "not a win");
            gained += won;
            if digest < round.best {
                round.best = digest;
                round.finder = sender;
            }
        }
        held.weight += gained;
        round.weight += gained;
        round.wins += nonces.len() as u32;
        if now.window == window {
            round.early += nonces.len() as u32;
        }
        table.put(&held).unwrap();
        rounds.put(&round).unwrap();
        PowerPlayUi::Held {
            window,
            account: sender,
            weight: held.weight,
            next: held.next,
            token: round.token,
            pot: round.pot,
            total: round.weight,
        }
        .emit(&[sender]);
        PowerPlayUi::Total {
            window,
            weight: round.weight,
            wins: round.wins,
            best: round.best,
            finder: round.finder,
        }
        .emit_public();
        gained
    }

    fn run_program(round: &Round, inputs: &[u8], count: usize) -> Vec<u8> {
        let program = program_account(get_service(), round.window);
        require(
            installed(program) == round.stored_program,
            "the round's program is not installed",
        );
        let mut answer = vec![0u8; count * OUTPUT_BYTES];
        let answered = native::call_into(
            get_service(),
            program,
            MethodNumber::new(0),
            inputs,
            0,
            &mut answer,
        );
        // No test can make this fail: a program of the round's hash
        // answers 16 bytes an input or traps, and a trap ends the
        // transaction. It is here so that an answer of any other length,
        // or a refusal, is never read as numbers.
        require(
            answered == Ok(answer.len()),
            "the round's program did not answer",
        );

        answer
    }

    /// The current round, if open. The caller pays no installation cost.
    /// The five fields are window, seed, difficulty, program hash and token.
    #[action]
    fn workRound() -> Option<(u32, Hash, u8, Hash, u32)> {
        round_info(now().window)
    }

    /// A specified round while it still accepts proofs. A caller can check
    /// the previous window here after a rollover, before submitting work.
    #[action]
    fn workAt(window: u32) -> Option<(u32, Hash, u8, Hash, u32)> {
        if takes(window, now().window) {
            round_info(window)
        } else {
            None
        }
    }

    fn round_info(window: u32) -> Option<(u32, Hash, u8, Hash, u32)> {
        RoundTable::read()
            .get_index_pk()
            .get(&window)
            .map(|r| (r.window, r.seed, r.difficulty, r.program, r.token))
    }

    /// Verify one application challenge. The calling service authenticates
    /// the owner, derives the challenge and fixes the minimum. Only the
    /// caller can allocate its scope. A zero result is a valid proof which
    /// did not reach the native round target.
    #[action]
    fn proveWork(
        scope: Hash,
        challenge: Hash,
        window: u32,
        owner: AccountNumber,
        nonce: u64,
        minimum: u8,
    ) -> u64 {
        let app = get_sender();
        let current = now().window;
        require(
            (1..=MAX_DIFFICULTY).contains(&minimum),
            "invalid application difficulty",
        );
        require(nonce != u64::MAX, "invalid application nonce");
        require(takes(window, current), "the round takes no more wins");
        let rounds = RoundTable::new();
        let Some(mut round) = rounds.get_index_pk().get(&window) else {
            abort_message("no such round");
        };
        let table = AppWorkTable::new();
        let mut pool = table
            .get_index_pk()
            .get(&(app, scope, window))
            .unwrap_or(AppWork {
                app,
                scope,
                window,
                weight: 0,
                awarded: false,
                spent: vec![],
            });
        require(!pool.awarded, "application scope already awarded");
        require(pool.spent.len() < 256, "application scope full");
        require(
            !pool.spent.contains(&challenge),
            "application challenge already used",
        );
        require(
            psibase::services::accounts::Wrapper::call().exists(owner),
            "unknown work owner",
        );

        // Scope the TICKET to this application. The round program remains
        // exactly the one installed for ordinary submit and its hash is
        // checked on every invocation. There is no caller-supplied digest.
        let seed = app_ticket_seed(&round.seed, app, &scope, &challenge);
        let ticket = Ticket {
            seed,
            difficulty: round.difficulty,
            owner: owner.value,
        };
        let answer = run_program(&round, &ticket.input(nonce).to_le_bytes(), 1);
        let digest = ticket.digest(
            nonce,
            u64::from_le_bytes(answer[..8].try_into().unwrap()),
            u64::from_le_bytes(answer[8..].try_into().unwrap()),
        );
        require(
            weight(&digest, minimum) != 0,
            "below application work target",
        );
        pool.spent.push(challenge);
        let won = weight(&digest, round.difficulty);
        if won != 0 {
            if pool.weight == 0 {
                round.holders = round.holders.checked_add(1).expect("too many holders");
            }
            pool.weight = pool
                .weight
                .checked_add(won)
                .expect("application weight overflow");
            round.weight = round
                .weight
                .checked_add(won)
                .expect("round weight overflow");
            round.wins = round.wins.checked_add(1).expect("too many wins");
            if current == window {
                round.early = round.early.checked_add(1).expect("too many early wins");
            }
            if digest < round.best {
                round.best = digest;
                // Credit public discovery to the authenticated caller.
                // A caller naming an owner cannot impersonate its account.
                round.finder = app;
            }
            rounds.put(&round).unwrap();
            PowerPlayUi::Total {
                window,
                weight: round.weight,
                wins: round.wins,
                best: round.best,
                finder: round.finder,
            }
            .emit_public();
        }
        table.put(&pool).unwrap();
        won
    }

    /// Assign the caller's reserved weight to one or more distinct
    /// accounts, in the caller's tie-break order. Existing solo weight
    /// and nonce floors are preserved. Credit and collection are the
    /// ordinary ones and still require the round to be closed.
    #[action]
    fn awardWork(scope: Hash, window: u32, winners: Vec<AccountNumber>) -> u64 {
        let app = get_sender();
        let pools = AppWorkTable::new();
        let Some(mut pool) = pools.get_index_pk().get(&(app, scope, window)) else {
            return 0;
        };
        if pool.awarded {
            return 0;
        }
        require((1..=16).contains(&winners.len()), "1 to 16 work winners");
        for (i, &winner) in winners.iter().enumerate() {
            require(!winners[..i].contains(&winner), "duplicate work winner");
            require(
                psibase::services::accounts::Wrapper::call().exists(winner),
                "unknown work winner",
            );
        }
        let gained = pool.weight;
        if gained != 0 {
            let rounds = RoundTable::new();
            let mut round = rounds
                .get_index_pk()
                .get(&window)
                .expect("missing work round");
            round.holders = round.holders.checked_sub(1).expect("missing work holder");
            let held = HeldTable::new();
            let count = winners.len() as u64;
            for (i, account) in winners.into_iter().enumerate() {
                let amount = gained / count + u64::from((i as u64) < gained % count);
                let mut row = held
                    .get_index_pk()
                    .get(&(window, account))
                    .unwrap_or_else(|| {
                        round.holders = round.holders.checked_add(1).expect("too many holders");
                        Held {
                            window,
                            account,
                            weight: 0,
                            next: 0,
                        }
                    });
                row.weight = row
                    .weight
                    .checked_add(amount)
                    .expect("held weight overflow");
                held.put(&row).unwrap();
                PowerPlayUi::Held {
                    window,
                    account,
                    weight: row.weight,
                    next: row.next,
                    token: round.token,
                    pot: round.pot,
                    total: round.weight,
                }
                .emit(&[account]);
            }
            rounds.put(&round).unwrap();
        }
        if closed(window, now().window) {
            pools.remove(&pool);
        } else {
            // No more work can be added, including a replay of an earlier
            // challenge, while this round still accepts ordinary submissions.
            pool.awarded = true;
            pool.weight = 0;
            pool.spent.clear();
            pools.put(&pool).unwrap();
        }
        gained
    }

    /// Drop expired replay data. An unallocated prize is never discarded.
    /// Any caller can release the space, for one scope at a time.
    #[action]
    fn pruneWork(app: AccountNumber, scope: Hash, window: u32) {
        require(closed(window, now().window), "the round still takes wins");
        let pools = AppWorkTable::new();
        if let Some(mut pool) = pools.get_index_pk().get(&(app, scope, window)) {
            if pool.weight == 0 {
                pools.remove(&pool);
            } else if !pool.spent.is_empty() {
                pool.spent.clear();
                pools.put(&pool).unwrap();
            }
        }
    }

    /// CREDITS AN ACCOUNT ITS SHARE OF A ROUND that can take no more
    /// wins: the pot by the weight of its wins over the weight of all,
    /// rounded down, added to what the account has earned. Anybody may
    /// ask, for any account. No token moves.
    ///
    /// Emits `Earned`, then `Held` with no weight (to the account),
    /// then `Gone` (public) where it was the round's last share.
    ///
    /// Refused: "no such round"; "the round still takes wins"; "the
    /// account holds nothing in that round"; "the account has an amount
    /// in another token to claim first"; "the pot does not hold this
    /// share: it is credited once the pot is filled".
    #[action]
    fn credit(window: u32, account: AccountNumber) {
        let state = state();
        let Some(round) = RoundTable::new().get_index_pk().get(&window) else {
            abort_message("no such round");
        };
        require(closed(window, now().window), "the round still takes wins");
        let Some(held) = HeldTable::new().get_index_pk().get(&(window, account)) else {
            abort_message("the account holds nothing in that round");
        };
        require(credit_held(&state, round, held), NOT_FILLED);
    }

    /// What `credit` does once it has the closed round and what the
    /// account holds in it. False, and nothing is changed: the service
    /// does not hold the share on top of all that is earned and not yet
    /// claimed.
    fn credit_held(state: &State, mut round: Round, held: Held) -> bool {
        let (window, account) = (held.window, held.account);
        let rounds = RoundTable::new();
        let table = HeldTable::new();
        let amount = share(round.pot, held.weight, round.weight);
        if amount > 0 {
            let earned = EarnedTable::new();
            let mut row = earned.get_index_pk().get(&account).unwrap_or(Earned {
                account,
                token: round.token,
                amount: 0,
            });
            require(
                row.token == round.token,
                "the account has an amount in another token to claim first",
            );
            let owed = OwedTable::new();
            let mut total = owed.get_index_pk().get(&round.token).unwrap_or(Owed {
                token: round.token,
                amount: 0,
            });
            let holds = Tokens::call().getBalance(round.token, get_service()).value;
            total.amount = match total.amount.checked_add(amount) {
                Some(sum) if sum <= holds => sum,
                _ => return false,
            };
            row.amount += amount;
            owed.put(&total).unwrap();
            earned.put(&row).unwrap();
            PowerPlayUi::Earned {
                account,
                token: row.token,
                amount: row.amount,
            }
            .emit(&[account]);
        }
        table.remove(&held);
        round.holders -= 1;
        // The newest round stays until another is opened: the next
        // round's difficulty and seed are made from it.
        let gone = round.holders == 0 && window != state.newest;
        if gone {
            rounds.remove(&round);
        } else {
            rounds.put(&round).unwrap();
        }
        PowerPlayUi::Held {
            window,
            account,
            weight: 0,
            next: 0,
            token: 0,
            pot: 0,
            total: 0,
        }
        .emit(&[account]);
        if gone {
            PowerPlayUi::Gone { window }.emit_public();
        }
        true
    }

    /// PAYS THE SENDER ALL IT HAS EARNED, in one transfer. Answers the
    /// amount.
    ///
    /// Emits `Paid` (to the sender).
    ///
    /// Refused: "you have nothing earned to claim".
    #[action]
    fn claim() -> u64 {
        match pay_earned(get_sender()) {
            Some(amount) => amount,
            None => abort_message("you have nothing earned to claim"),
        }
    }

    /// PAYS THE SENDER WHAT IS THEIRS BY NOW, in one transfer: first it
    /// is credited its share of every round it holds something in that
    /// takes no more wins AT THE TIME OF THE BLOCK BEING MADE (the oldest
    /// first, at most 8 of them, and only rounds paid in the token of
    /// what it has earned already; the rest are for the next `collect`),
    /// then it is paid all it has earned. Answers the amount paid.
    ///
    /// The sender needs no clock: the chain decides which of its rounds
    /// are closed. A round that still takes wins is left as it is.
    ///
    /// WHERE THE SERVICE DOES NOT HOLD A SHARE (`credit`'s rule), the
    /// crediting stops at that round: the rounds before it are paid, and
    /// that round and the ones after it wait for the next `collect`. One
    /// round the balance does not cover never keeps back the others.
    ///
    /// Emits what `credit` does for each round, then `Paid` (to the
    /// sender) where something was paid.
    ///
    /// Refused: "none of your rounds has closed yet" (nothing was
    /// earned and no round of the sender's is closed); "the pot does not
    /// hold this share: it is credited once the pot is filled" (nothing
    /// was earned, and the oldest closed round's share is not held).
    #[action]
    fn collect() -> u64 {
        let account = get_sender();
        let state = state();
        let window = now().window;
        let mut token = EarnedTable::read()
            .get_index_pk()
            .get(&account)
            .map(|row| row.token);
        let mine: Vec<Held> = HeldTable::read()
            .get_index_by_account()
            .range((account, 0)..=(account, u32::MAX))
            .take_while(|held| closed(held.window, window))
            .take(MAX_COLLECT)
            .collect();
        let (mut credited, mut unfilled) = (false, false);
        for held in mine {
            let round = RoundTable::read().get_index_pk().get(&held.window).unwrap();
            // The service keeps one amount an account, in one token.
            if *token.get_or_insert(round.token) != round.token {
                break;
            }
            if !credit_held(&state, round, held) {
                unfilled = true;
                break;
            }
            credited = true;
        }
        match pay_earned(account) {
            Some(amount) => amount,
            None if credited => 0,
            None if unfilled => abort_message(NOT_FILLED),
            None => abort_message("none of your rounds has closed yet"),
        }
    }

    /// Pays `account` all it has earned, in one transfer, adds it to all
    /// it was ever paid of that token, and says both to it (`Paid`).
    /// None: it has nothing earned.
    fn pay_earned(account: AccountNumber) -> Option<u64> {
        let earned = EarnedTable::new();
        let row = earned.get_index_pk().get(&account)?;
        let owed = OwedTable::new();
        let mut total = owed.get_index_pk().get(&row.token).unwrap();
        total.amount -= row.amount;
        if total.amount == 0 {
            owed.remove(&total);
        } else {
            owed.put(&total).unwrap();
        }
        earned.remove(&row);
        Tokens::call().transfer(
            row.token,
            Address::own(get_service()),
            Address::own(account),
            row.amount.into(),
            Memo::new("PoWer Play".into()).unwrap(),
            Vec::new(),
            psibase::services::tokens::TransferFlags::NONE,
            psibase::services::tokens::Terms::NONE,
        );
        let paid = PaidTable::new();
        let mut ever = paid
            .get_index_pk()
            .get(&(account, row.token))
            .unwrap_or(Paid {
                account,
                token: row.token,
                amount: 0,
            });
        ever.amount += row.amount;
        paid.put(&ever).unwrap();
        PowerPlayUi::Paid {
            account,
            token: row.token,
            paid: ever.amount,
        }
        .emit(&[account]);
        Some(row.amount)
    }
}

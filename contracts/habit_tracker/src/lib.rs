#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct HabitTracker;

#[contractimpl]
impl HabitTracker {
    /// Initialize the contract with an admin address
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"admin", &admin);
    }

    /// Admin creates a new habit challenge
    /// habit_id: unique identifier for the habit
    /// name: name of the habit
    /// stake_amount: amount user must stake to join
    /// duration_days: number of days for the habit challenge
    pub fn create_habit(
        env: Env,
        admin: Address,
        habit_id: u64,
        name: String,
        stake_amount: u64,
        duration_days: u64,
    ) {
        admin.require_auth();

        let stored_admin: Address = env.storage().instance().get(&"admin").unwrap();
        if admin != stored_admin {
            panic!("Not authorized: not admin");
        }

        let habits: Map<u64, (String, u64, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"habits")
            .unwrap_or(Map::new(&env));

        if habits.contains_key(habit_id) {
            panic!("Habit ID already exists");
        }

        // (name, stake_amount, duration_days, participant_count, completed)
        let habit = (name, stake_amount, duration_days, 0u64, false);

        let mut updated_habits = habits;
        updated_habits.set(habit_id, habit);
        env.storage().instance().set(&"habits", &updated_habits);
    }

    /// User joins a habit by staking
    /// habit_id: the habit to join
    /// user: the user's address
    pub fn join_habit(env: Env, habit_id: u64, user: Address) {
        user.require_auth();

        let mut habits: Map<u64, (String, u64, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"habits")
            .unwrap_or(Map::new(&env));

        let habit = habits.get(habit_id).unwrap_or_else(|| panic!("Habit not found"));

        if habit.4 {
            panic!("Habit already completed");
        }

        let mut participants: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"participants")
            .unwrap_or(Map::new(&env));

        let key = (habit_id, user.clone());
        if participants.contains_key(key.clone()) {
            panic!("Already joined this habit");
        }

        // Initialize check-in count to 0 for this participant
        let mut updated_participants = participants;
        updated_participants.set(key, 0u64);

        // Update participant count: (name, stake_amount, duration_days, participant_count, completed)
        let updated_habit = (habit.0, habit.1, habit.2, habit.3 + 1, habit.4);
        habits.set(habit_id, updated_habit);

        env.storage().instance().set(&"habits", &habits);
        env.storage().instance().set(&"participants", &updated_participants);
    }

    /// User checks in for a habit
    /// habit_id: the habit to check in for
    /// user: the user's address
    pub fn check_in(env: Env, habit_id: u64, user: Address) {
        user.require_auth();

        let habits: Map<u64, (String, u64, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"habits")
            .unwrap_or(Map::new(&env));

        let habit = habits.get(habit_id).unwrap_or_else(|| panic!("Habit not found"));

        if habit.4 {
            panic!("Habit already completed");
        }

        let mut participants: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"participants")
            .unwrap_or(Map::new(&env));

        let key = (habit_id, user.clone());
        let current_count = participants.get(key.clone()).unwrap_or_else(|| panic!("Not a participant"));

        let mut updated_participants = participants;
        updated_participants.set(key, current_count + 1);

        env.storage().instance().set(&"participants", &updated_participants);
    }

    /// Admin resolves the habit and returns stake to compliant users
    /// Compliant users are those who checked in at least once
    /// habit_id: the habit to resolve
    pub fn resolve_habit(env: Env, admin: Address, habit_id: u64) {
        admin.require_auth();

        let stored_admin: Address = env.storage().instance().get(&"admin").unwrap();
        if admin != stored_admin {
            panic!("Not authorized: not admin");
        }

        let mut habits: Map<u64, (String, u64, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"habits")
            .unwrap_or(Map::new(&env));

        let habit = habits.get(habit_id).unwrap_or_else(|| panic!("Habit not found"));

        if habit.4 {
            panic!("Habit already resolved");
        }

        // Mark as completed: (name, stake_amount, duration_days, participant_count, completed)
        let updated_habit = (habit.0, habit.1, habit.2, habit.3, true);
        habits.set(habit_id, updated_habit);

        env.storage().instance().set(&"habits", &habits);

        // Note: Actual stake transfer requires integration with
        // Stellar's token/asset system. Compliant participants
        // (check_in_count > 0) would receive their stake back.
    }

    /// Get habit details
    /// Returns (name, stake_amount, duration_days, participant_count, completed)
    pub fn get_habit(env: Env, habit_id: u64) -> (String, u64, u64, u64, bool) {
        let habits: Map<u64, (String, u64, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"habits")
            .unwrap_or(Map::new(&env));

        habits.get(habit_id).unwrap_or_else(|| panic!("Habit not found"))
    }

    /// Get participant check-in count for a habit
    pub fn get_check_in_count(env: Env, habit_id: u64, user: Address) -> u64 {
        let participants: Map<(u64, Address), u64> = env
            .storage()
            .instance()
            .get(&"participants")
            .unwrap_or(Map::new(&env));

        let key = (habit_id, user);
        participants.get(key).unwrap_or(0u64)
    }
}

# Blasto Bug Rush

Copy the prompt below into Roblox Studio Assistant to start building the game. This is a design prompt. The [coaster puzzle](seats.blasto) is a working Blasto example you can run separately with `blasto test examples/roblox/seats.blasto`. It has two tests. Run `blasto examples/roblox/seats.blasto` to see the first answer.

## Prompt for Roblox Studio

Build a playable Roblox Studio game called **Blasto Bug Rush** in Luau. Start from a blank baseplate. Make it fun for someone who has never written code. The first minute should feel like riding a roller coaster, catching a runaway bug and saving the park with friends.

## Make the first minute count

Open on a bright cliffside amusement park at sunset. A teal coaster whips past and splashes into a giant pile of pink foam. A tiny orange mechanical beetle zooms away carrying a glowing plus sign. A sign flashes “Wrong platform! Catch that bug!”

1. Give the player control immediately. Chase the beetle across three bouncy rooftops. Collect glowing bolts on the way. Missing a jump pops the player back onto the last roof.
2. Catch the beetle to light up a repair station. It shows a little working model of the coaster. A sign over the blue platform says **6**. The cart keeps rolling to **5** and falling into foam. The number of seats sets the platform for each run.
3. Show two rows of three campers waiting for the ride. Ask “How many seats do we need?” Show three big buttons with pictures and numbers. **2 + 3**, **2 × 3**, **3 − 2**. Let players tap to preview how many seats appear.
4. Whoever reaches the station first can try the fix. Friends can ride the miniature test cart, cheer, or suggest a different button. Keep the challenge playable alone. Use the selected operation again with 3 rows of 4 seats. This time the target platform is **12**. If the answer is wrong, show the extra or missing seats, play a funny squeak and let everyone try again immediately. Give a visual hint after two misses.
5. When both tests pass, the player hits **Ship fix**. The rails snap into place, lights sweep around the park, and the beetle becomes a friendly pet. Open the gate and let everyone ride the full-size coaster together. Give every active participant a souvenir ticket. Put the next broken attraction in view from the top of the ride.

## Give the game Blasto’s personality

Blasto is a programming language. Its tools can suggest a fix, test it on a copy and leave the final decision to a person. Turn that idea into a game. Let players **catch a bug, test a fix, then make it real**. Keep instructions short enough to read while moving.

The repair station has an optional **See the code** tab. On the coaster show the real Blasto rule below. Animate the change from `+` to `*`. Show a green light next to each passing example.

```blasto
function seats(rows: u32, per_row: u32): u32 {
    return rows * per_row;
}

test(seats(2, 3) === 6);
test(seats(3, 4) === 12);

function main(): void {
    console.log(seats(2, 3));
}
```

```output
6
```

A button marked **Ask Bit** lets the pet suggest a change. Use preset hints. Sometimes Bit gets it wrong. Let players test its suggestion and reject it. No model account or outside service is needed.

## Keep the park worth revisiting

After the first attraction works, add two more. Give each its own movement challenge and reward.

- **Moon Bounce** has a low-gravity obstacle course. A jump pad fires once instead of three times. Players choose the number of repeats, test with a toy astronaut, then launch themselves through floating rings.
- **Glow River** has a raft race. The wrong gate opens at night. Fix a simple “if it’s dark, switch on the lights” rule. Ride the glowing rapids to a secret cave.

A complete run opens the **Bug Parade**. Players ride a float with the beetles they rescued. Randomize the safe puzzle numbers and bolt locations on each run. Award cosmetic pet trails, cart colors and funny hats. Skip purchases, ads and daily penalties.

## Build it in Roblox Studio

- Use original shapes and assets. Make the park colorful, readable and full of motion. Use teal for working rides, orange beetles for trouble and big checkmarks for success. Pair every color cue with a shape or label. Include a reduced-motion option.
- Support solo and 2–6 player co-op, keyboard, touch and controller. Use large controls, short camera moves and a skip button. Make rides replayable.
- Use Luau for all gameplay. Blasto snippets are display text. Use a small table of approved puzzle choices and fixed Luau functions for the results. Never execute player text, call external AI services or enable arbitrary code loading.
- Let the server own puzzle state, valid choices, checkpoints, ride access and rewards. Check distance, puzzle ID, current stage and cooldown. Players cannot grant themselves tickets. Handle two simultaneous repairs, a player leaving mid-puzzle and joining during a ride.
- Use a shared puzzle module in ReplicatedStorage, server logic in ServerScriptService and interface code in StarterGui or StarterPlayerScripts. Build a simple track with waypoints and a seat that carries the player safely. Include clear reset and dismount behavior.
- Start with a complete playable coaster level. Build the park, beetle chase, repair station, working ride and reward before expanding. Create the actual objects and scripts when Studio tools are available. Otherwise provide the exact Explorer layout, full scripts and installation steps. Keep all required assets inside the place.

## Test before calling it done

Run Play Solo and a two-player Studio test. Confirm a wrong answer makes a funny, reversible mistake. Confirm a correct fix opens the ride, both players can ride and nobody gets duplicate tickets. Confirm a player who misses the jump or leaves the repair station cannot block the next player. Check the interface at phone size. Report what you built, what you tested and what still needs work.

# PoWer Play

Try WebAssembly proof of work in your browser. Pull the red handle for a spin, then open **Spin details** to see how many attempts your device made.

## Practice

Practice spins run locally. Two matching symbols score points. Three matching symbols score more. Points stay on this device, cost nothing and have no cash value.

The first spin asks for permission to use your processor. Each spin runs for up to three seconds. Auto pull repeats until you stop it. Press **Stop** or leave the app to end a spin. The work consumes power and can warm your device.

## Network rounds

Open **Rewards** to check whether the network has configured a reward pool. A fresh PsiDE development chain has no funded pool.

On a configured network, each seven-minute round has a WebAssembly program generated from its seed. The browser checks the program hash before starting. When you choose live play, the app submits qualifying results under your account. The service runs the program again to verify them and records shares of the pool.

**Collect** requests your share for closed rounds. Your share depends on the accepted work and the available funds. Submissions and claims use account resources. The network chooses the reward token. No payout is guaranteed.

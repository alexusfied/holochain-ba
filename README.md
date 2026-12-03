# Holochain Ba

## Environment Setup

> PREREQUISITE: set up the [holochain development environment](https://developer.holochain.org/docs/install/).

Enter the nix shell by running this in the root folder of the repository: 

```bash
nix develop
npm install
```

**Run all the other instructions in this README from inside this nix shell, otherwise they won't work**.

## Starting the institution agent and importing an event

You need to run all the following commands in this order to start one agent which represents the institution and import an event. Make sure that you are at the project root before you start.

First, you need to build the happ:
```
npm run build:happ
```

Then create an empty conductor:
```
hc sandbox create
hc sandbox run
```

This starts the conductor process and also prints the admin_port, which you will need later. Run the following command from a new terminal window.

To start the institution agent and set its key as the progenitor key, you need to run the setup command from the CLI. Therefore, you need to change to the CLI directory first

```
cd ./cli
```

Now, you can run the setup command. Take the admin port from the hc sandbox run output.
```
cargo run -- setup <ADMIN_PORT> ../workdir/holochain-ba.happ institution
```

This prints the app port, which you will need in the next step.

Finally, you can import a sample event. Take the app port from the setup output. The admin port is the same as before:
```
cargo run -- import ../test_data/full-event.json <ADMIN_PORT> <APP_PORT> institution
```

## Viewing imported events from the UI

The conductor needs to be running and the setup step from above needs to be done for the UI to work. Run this from the project root and use the admin and app port from the earlier steps.

```
VITE_ADMIN_PORT=<ADMIN_PORT> VITE_APP_PORT=<APP_PORT> VITE_APP_ID=institution UI_PORT=9234 npm run start --workspace ui
```

Then open your browser and go to http://localhost:9234. You can also run the import command via the CLI to add the sample event if you haven't done so already.

## Running the tests

Run the following command from the project root:
```
npm run test
```

## Setting up local machine to run tests
1. Ensure NodeJS and NPM are installed on your machine. Check https://docs.npmjs.com/downloading-and-installing-node-js-and-npm for further instructions.
2. Open a terminal in the directory containing this README file
3. Run `npm install` to download all necessary dependencies
4. Verify a `node_modules` directory is created containing the downloaded dependencies

## Running the tests
### Prerequisites
It is advisable to start the local webserver for the app manually before running the tests.
If the server is not running the test run command will start it. Due to the startup time the test might time out before the server is started leading to failed tests.
To start the server manually beforehand:
1. Open a terminal in the root of the app repository (not the directory containing this README)
2. Run `dx serve --platform web --port 8080`
3. Wait for the server to be started

### On CLI
1. Open a terminal in the directory containing this README file
2. Run `npx playwright test`
3. After waiting for the tests to complete, run `npx playwright show-report` to open a test report in the browser

Please note that Webkit based tests currently fail if run in parallel.
Since Chromium and Firefox based tests run without a problem, this was not prioritized as an issue yet.

### GUI mode
Running the tests in GUI mode allows to observe each step of the test in a browser window showing the app.
This makes it easier to find the cause of failing tests.
1. Open a terminal in the directory containing this README file
2. Run `npx playwright test --ui`
3. In the opened GUI window, choose individual tests to run or run all of them

## Local constants used in tests
Some tests require secret parameters like API tokens or additional constants specific to the test machine they run on.
Those are to be stored in a file called `local_constants.js.js` inside the `playwright_tests` directory.
This file is not intended to be committed to the VCS.
In order to run tests on a new machine please create a file called `local_constants.js` inside the `playwright_tests` directory.
Copy the content of the file `local_constants_example.js` into it and adapt all constants according to your setup.

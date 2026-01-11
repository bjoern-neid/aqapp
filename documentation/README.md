# AQApp Documentation

This documentation was created with [zudoku](https://zudoku.dev/docs).

## Start Web Server

1. Install [node.js](https://nodejs.org/en/download)
2. Open a terminal and navigate into this folder (`/documentation`)
3. Install `zudoku`
    ```bash
    npm install zudoku@latest
    ```
4. Start the web server
    ```bash
    mpm run dev
    ```
5. Open [http://localhost:3000](http://localhost:3000) with your browser to see the live results of this documentation

## Create Static Site

You may want to create static HTML, CSS, JavaScript files to host with your web server.

1. Follow the steps from above to install `node.js` and `zudoku`
2. Run `npm run build`
3. Find the static distribution in the `./dist` folder

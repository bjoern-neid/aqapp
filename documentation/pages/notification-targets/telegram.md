---
title: Telegram
---

The Telegram notification target allows sending notifications to a telegram chat.

## Prerequisites

In order to receive messages, a bot as well as a chat with the bot must be created.
Create a bot by following the instructions in Telegram's [tutorial](https://core.telegram.org/bots/tutorial) and obtain your bot token.

Obtain the id of the chat to which the notifications will be sent:
1. Open a chat with the bot by following the link sent by @BotFather
2. Open https://api.telegram.org/bot[your-bot-token]/getUpdates in a web browser
3. Find the chat id in the response

## Configuration

The following attributes must be provided to set up a Telegram target:

| Attribute | Description                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------- |
| ID        | Unique ID of the notification target. No other target can have the same id on the respective ESP. |
| Bot token | The bot token of the bot used for sending messages                                                |
| Chat id   | The id of the chat to which the notifications shall be sent                                       |

When saving a Telegram target the bot token and chat id are validated to ensure working credentials are provided.
To test the notification target, use the notify action to send a message to the configured target.

In addition, advanced options can be enabled if desired. Those include the following API parameters:

- Business connection id
- Message thread id
- Message effect id
- Disable notification
- Protect content
- Allow paid broadcast

Note that the advanced parameters are not validated.
If used incorrectly, the notification target might not work as intended.
It is recommended to only use the basic parameters.
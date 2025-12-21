# dodo-assignment

## How to Run the Project

1. Clone the repository:

   ```bash
   git clone <repo-url>
   ```

2. Navigate to the project directory:

   ```bash
   cd dodo-assignment
   ```

3. Start the services using Docker Compose:

   ```bash
   docker-compose up
   ```

---

## API Usage (Postman)

* An `api.json` file is already shared in the repository.
  Import this file into **Postman**.

### User Signup & Login

1. **Signup Users**

    * Run `signup1` to create User 1
    * Run `signup2` to create User 2

2. **Login Users**

    * Run `login1` to log in as User 1
    * Run `login2` to log in as User 2

### API Key & Transactions

* After logging in as **User 1**, use `generate_api_key` to generate an API key for that user.
* Perform transactions using the generated API key.
* Repeat the same steps for **User 2**.

---

## Webhook

* The webhook URL is already configured and mentioned in the Postman collection.

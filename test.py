import requests

def main():
    # 🔄 Change 'vote-nginx-lb-1' to '127.0.0.1' or 'localhost'
    print("username: admin")
    print("password: ")
    url = "http://localhost/add_candidate" 
    headers = {
        "Content-Type": "application/json"
    }
    # This raw JSON string token is formatted perfectly for Axum's Json<String> extractor!
    data = '["azerty"]' 

    try:
        response = requests.post(url, headers=headers, data=data)
        print("Status Code:", response.status_code)
        print("Response Body:", response.text)
    except Exception as e:
        print("Error:", e)

if __name__ == "__main__":
    main()
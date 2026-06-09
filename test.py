import urllib.request
import urllib.error
import time

# --- CONFIGURATION ---
# Change this to your server's delete endpoint (e.g., deleting a specific item or resetting votes)
TARGET_URL = "http://localhost:8080/kill" 
# ---------------------

def send_delete_request():
    print(f"Sending DELETE request to: {TARGET_URL}...")
    
    # Create the request and explicitly set the HTTP method to 'DELETE'
    req = urllib.request.Request(TARGET_URL, method='DELETE')
    
    start_time = time.time()
    try:
        with urllib.request.urlopen(req, timeout=5) as response:
            status = response.getcode()
            duration = (time.time() - start_time) * 1000
            
            print("\n--- SUCCESS ---")
            print(f"Status Code: {status}")
            print(f"Response Time: {duration:.1f}ms")
            
            # Read and print the server's response body if it returned text
            response_body = response.read().decode('utf-8')
            if response_body:
                print(f"Server Response: {response_body}")
                
    except urllib.error.HTTPError as e:
        print("\n--- SERVER ERROR ---")
        print(f"HTTP Status Code: {e.code}")
        print(f"Reason: {e.reason}")
    except urllib.error.URLError as e:
        print("\n--- CONNECTION FAILED ---")
        print(f"Could not reach server: {e.reason}")

if __name__ == "__main__":
    send_delete_request()
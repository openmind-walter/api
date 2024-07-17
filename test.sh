API_HOST=http://localhost:8080/v1/api/auth

echo '{"USERNAME":"sadmin","PASSWORD":"sadmin", "COUNTRY_CODE": "US"}' > /tmp/LOGIN_DATA

echo '{"USERNAME":"sub_one","PASSWORD":"sub_one", "COUNTRY_CODE": "US"}' > /tmp/LOGIN_DATA

API_HOST=https://scratch-api.aggregator.club/v1/api/auth
echo '{"USERNAME":"test_suba","PASSWORD":"test_suba", "COUNTRY_CODE": "US"}' > /tmp/LOGIN_DATA

JWT=$(curl -XPOST $API_HOST/user_login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 -c cookies.txt | jq -r .access_token)
curl -v -X POST -H "Authorization: Bearer ${JWT}" $API_HOST/renew -b cookies.txt --referer http://localhost:3100


curl -XPOST $API_HOST/logout -H "Content-Type: application/json"  -H "Authorization: Bearer ${JWT}" --referer http://localhost:3100 -c cookies.txt


curl -XPOST $API_HOST/user_login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 -c cookies.txt

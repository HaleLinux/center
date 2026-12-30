# Without anything to talk to: no system bus, no services.
. lib.sh
hale-center & center=$!
sleep 4
shot alone-1-status
page 2; shot alone-2-look
page 3; shot alone-3-updates
page 4; shot alone-4-memo
page 5; shot alone-5-history
page 6; input tap 28 wait 3000        # Enter: make the report
shot alone-6-report
ok "it stays without the services" kill -0 $center
cost "without services" $center 2
input down 29 tap 16 up 29 wait 800   # Ctrl+Q
wait $center; ok "Ctrl+Q ends it without an error" test $? = 0
end

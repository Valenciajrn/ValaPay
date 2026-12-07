var HORIZON='https://horizon-testnet.stellar.org';
var RPC_URL='https://soroban-testnet.stellar.org';
var FRIENDBOT='https://friendbot.stellar.org';
var XLM_SAC='CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC';
var USDC_SAC='CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA';
var USDC_ISSUER='GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5';
var SOROSWAP_ROUTER='CCJUD55AG6W5HAI5LRVNKAE5WDP5XGZBUDS5WNTIVDU7O264UZZE7BRD';
var latestLedger=null, wallet=null, recipient=null;
function $(id){return document.getElementById(id)}
function short(s){return s?s.slice(0,8)+'…'+s.slice(-8):''}
function stroops(x){return BigInt(Math.round(parseFloat(x)*1e7))}
function fromStroops(b){return (Number(b)/1e7).toLocaleString(undefined,{maximumFractionDigits:7})}
function showErr(id,msg){var e=$(id);e.style.display='block';e.innerHTML='<b>The live testnet could not be reached, or the transaction was rejected.</b><br><span class="sub">'+msg+'</span><br><span class="sub">Nothing was faked or simulated — check your connection and try again.</span>'}
function hideErr(id){$(id).style.display='none'}
function netErr(what){return what+' failed. The live Stellar testnet (Horizon / Soroban RPC / Friendbot) could not be reached or returned an error.'}
function sdkReady(){return !!(window.StellarSdk&&StellarSdk.Keypair&&StellarSdk.rpc)}
function rpcServer(){return new StellarSdk.rpc.Server(RPC_URL)}
function addrScVal(a){return new StellarSdk.Address(a).toScVal()}
function i128ScVal(b){return StellarSdk.nativeToScVal(b,{type:'i128'})}
function renderSteps(el,steps,states){el.innerHTML=steps.map(function(s,i){var st=states[i]||'';var icon=st==='done'?'✓':(st==='failed'?'✕':(i+1));return '<div class="step '+st+'"><i>'+icon+'</i><div><b>'+s[0]+'</b><br><span class="sub">'+s[1]+'</span></div></div>'}).join('')}
function sleep(ms){return new Promise(function(r){setTimeout(r,ms)})}

// Tabs
document.querySelectorAll('.tab').forEach(function(b){b.onclick=function(){document.querySelectorAll('.tab').forEach(function(x){x.classList.remove('active')});b.classList.add('active');['send','swap','cash'].forEach(function(k){$('panel-'+k).style.display=k===b.dataset.tab?'block':'none'})}});

// Live ledger + feed — real data only; on failure, say so.
function loadLive(){
 fetch(HORIZON+'/ledgers?order=desc&limit=1').then(function(r){if(!r.ok)throw new Error('horizon');return r.json()}).then(function(j){var l=j._embedded.records[0];latestLedger=parseInt(l.sequence);$('liveDot').className='dot';$('liveLedger').textContent='Live · Ledger #'+latestLedger.toLocaleString()+' closed '+new Date(l.closed_at).toLocaleTimeString();$('statLedger').textContent='#'+latestLedger.toLocaleString();$('statOps').textContent=l.successful_transaction_count+' tx · '+l.operation_count+' ops'}).catch(function(){$('liveDot').className='dot err';$('liveLedger').textContent='Horizon testnet unreachable — check your connection; live data will appear when it responds.'});
 fetch(HORIZON+'/transactions?order=desc&limit=6').then(function(r){if(!r.ok)throw new Error('horizon');return r.json()}).then(function(j){$('feed').innerHTML=j._embedded.records.map(function(tx){return '<div class="tx"><a class="mono" target="_blank" rel="noopener" href="https://stellar.expert/explorer/testnet/tx/'+tx.hash+'">'+short(tx.hash)+'</a><br><span class="sub">Ledger '+tx.ledger+' · '+tx.operation_count+' op(s) · fee '+(parseInt(tx.fee_charged)/1e7)+' XLM · '+new Date(tx.created_at).toLocaleTimeString()+'</span></div>'}).join('')}).catch(function(){$('feed').textContent='Could not load the live feed — Horizon testnet could not be reached. Try Refresh, or check horizon-testnet.stellar.org directly.'});
}
$('refreshFeed').onclick=loadLive; loadLive(); setInterval(loadLive,20000);

// Balances — always read fresh from Horizon.
function refreshBalances(){
 if(!wallet)return Promise.resolve();
 return fetch(HORIZON+'/accounts/'+wallet.publicKey()).then(function(r){if(!r.ok)throw new Error('horizon');return r.json()}).then(function(a){
  var x=a.balances.filter(function(b){return b.asset_type==='native'})[0];
  var u=a.balances.filter(function(b){return b.asset_code==='USDC'&&b.asset_issuer===USDC_ISSUER})[0];
  if(x)$('balance').textContent=parseFloat(x.balance).toLocaleString()+' XLM (test)';
  $('usdcBalance').textContent=u?parseFloat(u.balance).toLocaleString()+' USDC (test)':'No USDC trustline yet — the Swap step adds one';
  $('cashUsdc').textContent=u?parseFloat(u.balance).toLocaleString()+' USDC (test)':'0 USDC — swap XLM → USDC first';
 }).catch(function(){ $('balance').textContent='Could not load — Horizon unreachable'; });
}

// Wallet: real keypair + Friendbot funding. No fallback, no fake wallet.
$('fundBtn').onclick=function(){
 hideErr('walletErr');
 if(!sdkReady()){showErr('walletErr','The Stellar SDK could not be loaded, so a wallet cannot be created here. Reload the page and try again.');return}
 $('walletMsg').textContent='Creating keypair and requesting Friendbot funding…'; $('fundBtn').disabled=true;
 var kp=StellarSdk.Keypair.random();
 fetch(FRIENDBOT+'/?addr='+encodeURIComponent(kp.publicKey())).then(function(r){if(!r.ok)throw new Error('friendbot');return r.json()}).then(function(){
  return fetch(HORIZON+'/accounts/'+kp.publicKey()).then(function(r){if(!r.ok)throw new Error('horizon');return r.json()})
 }).then(function(){
  wallet=kp;
  $('walletBox').style.display='block';$('pubKey').textContent=kp.publicKey();$('acctLink').href='https://stellar.expert/explorer/testnet/account/'+kp.publicKey();
  $('walletMsg').textContent='Funded on testnet. You can now send and swap for real below.';
  return refreshBalances();
 }).catch(function(){showErr('walletErr',netErr('Friendbot funding')+' Testnet faucets are sometimes rate-limited — wait a minute and try again.')}).finally(function(){$('fundBtn').disabled=false});
};

// Recipient: a second real Friendbot-funded account to receive the send.
$('destBtn').onclick=function(){
 hideErr('sendErr');
 if(!sdkReady()){showErr('sendErr','The Stellar SDK could not be loaded. Reload the page and try again.');return}
 $('destBtn').disabled=true;$('destBtn').textContent='Creating & funding recipient…';
 var kp=StellarSdk.Keypair.random();
 fetch(FRIENDBOT+'/?addr='+encodeURIComponent(kp.publicKey())).then(function(r){if(!r.ok)throw new Error('friendbot');return r.json()}).then(function(){
  recipient=kp;$('sendDest').value=kp.publicKey();$('destBtn').textContent='Recipient funded: '+short(kp.publicKey())+' — create another';
 }).catch(function(){showErr('sendErr',netErr('Friendbot funding for the recipient'));$('destBtn').textContent='Create & fund a recipient wallet'}).finally(function(){$('destBtn').disabled=false});
};

// Generic Soroban contract invocation: build → prepare (simulate) → sign → submit → poll until final.
function invokeContract(contractId,method,args){
 var server=rpcServer();
 return server.getAccount(wallet.publicKey()).then(function(account){
  var contract=new StellarSdk.Contract(contractId);
  var tx=new StellarSdk.TransactionBuilder(account,{fee:'100000',networkPassphrase:StellarSdk.Networks.TESTNET}).addOperation(contract.call.apply(contract,[method].concat(args))).setTimeout(120).build();
  return server.prepareTransaction(tx).then(function(prepared){
   prepared.sign(wallet);
   return server.sendTransaction(prepared).then(function(sent){
    if(sent.status==='ERROR')throw new Error('Submission rejected by the Soroban RPC: '+JSON.stringify(sent.errorResult||sent.status));
    var hash=sent.hash, tries=0;
    function poll(){
     return server.getTransaction(hash).then(function(res){
      if(res.status==='SUCCESS')return {hash:hash,returnValue:res.returnValue,ledger:res.ledger};
      if(res.status==='FAILED')throw new Error('The transaction failed on-chain. Hash: '+hash);
      if(++tries>40)throw new Error('Timed out waiting for the transaction to finalise. Check hash '+hash+' on Stellar Expert.');
      return sleep(1500).then(poll);
     });
    }
    return poll();
   });
  });
 });
}
function readContract(contractId,method,args,sourcePub){
 var server=rpcServer();
 return server.getAccount(sourcePub).then(function(account){
  var contract=new StellarSdk.Contract(contractId);
  var tx=new StellarSdk.TransactionBuilder(account,{fee:'100',networkPassphrase:StellarSdk.Networks.TESTNET}).addOperation(contract.call.apply(contract,[method].concat(args))).setTimeout(60).build();
  return server.simulateTransaction(tx).then(function(sim){
   if(StellarSdk.rpc.Api.isSimulationError(sim))throw new Error(sim.error||'Simulation error');
   var r=sim.result; if(!r||!r.retval)throw new Error('The contract returned no value.');
   return StellarSdk.scValToNative(r.retval);
  });
 });
}

// SEND — real transfer() on the XLM Stellar Asset Contract.
$('sendBtn').onclick=function(){
 hideErr('sendErr');$('sendReceipt').style.display='none';
 var amt=parseFloat($('sendAmt').value)||0, dest=$('sendDest').value.trim();
 var steps=[['Build the contract call','transfer(from, to, amount) on the XLM Stellar Asset Contract'],['Simulate & sign','Soroban RPC simulates the call; your keypair signs in-browser — the secret key never leaves this page'],['Submit to the Soroban RPC','The signed invocation goes to soroban-testnet.stellar.org'],['Confirmed on-chain','The transfer lands in a closed ledger; verify it by its hash']];
 if(!wallet){showErr('sendErr','No wallet yet. Create & fund a testnet wallet in step 1 first — sends only happen from a real funded wallet.');return}
 if(!sdkReady()){showErr('sendErr','The Stellar SDK could not be loaded. Reload the page and try again.');return}
 if(amt<=0||!(window.StellarSdk.StrKey&&StellarSdk.StrKey.isValidEd25519PublicKey(dest))){showErr('sendErr','Enter an amount above zero and a valid destination — an existing testnet account address, 56 characters starting with G. Use the button above to create & fund a recipient.');return}
 var states=['active','','',''];renderSteps($('sendSteps'),steps,states);$('sendBtn').disabled=true;
 invokeContract(XLM_SAC,'transfer',[addrScVal(wallet.publicKey()),addrScVal(dest),i128ScVal(stroops(amt))]).then(function(res){
  renderSteps($('sendSteps'),steps,['done','done','done','done']);
  $('sendReceipt').style.display='block';
  $('sendReceipt').innerHTML='<b>✓ Real transfer confirmed on testnet</b><br>'+amt+' XLM moved through the XLM Stellar Asset Contract to <span class="mono">'+short(dest)+'</span>.<br>Hash: <a class="mono" target="_blank" rel="noopener" href="https://stellar.expert/explorer/testnet/tx/'+res.hash+'">'+res.hash+'</a>'+(res.ledger?'<br><span class="sub">Ledger '+res.ledger+'</span>':'');
  return refreshBalances();
 }).catch(function(e){
  renderSteps($('sendSteps'),steps,['done','failed','','']);
  showErr('sendErr','The XLM contract transfer did not complete. '+(e&&e.message?e.message:netErr('The transfer')));
 }).finally(function(){$('sendBtn').disabled=false});
};

// SWAP — live quote, then a real swap through the Soroswap router.
function swapPath(){return StellarSdk.xdr.ScVal.scvVec([addrScVal(XLM_SAC),addrScVal(USDC_SAC)])}
function getQuote(){
 var amt=parseFloat($('swapAmt').value)||0;
 if(!wallet)return Promise.reject(new Error('No wallet yet — create & fund one in step 1 first.'));
 if(amt<=0)return Promise.reject(new Error('Enter an amount of XLM above zero.'));
 return readContract(SOROSWAP_ROUTER,'get_amounts_out',[i128ScVal(stroops(amt)),swapPath()],wallet.publicKey()).then(function(amounts){
  if(!amounts||!amounts.length)throw new Error('The router returned no quote for this path.');
  var out=amounts[amounts.length-1];
  $('swapOut').textContent=fromStroops(out)+' USDC';
  $('swapMin').textContent=fromStroops(out*995n/1000n)+' USDC minimum';
  return out;
 });
}
$('quoteBtn').onclick=function(){
 hideErr('swapErr');$('quoteBtn').disabled=true;
 getQuote().then(function(){$('swapReceipt').style.display='none'}).catch(function(e){showErr('swapErr','No live quote could be read from the Soroswap router. '+(e&&e.message?e.message:netErr('The quote')))}).finally(function(){$('quoteBtn').disabled=false});
};
function ensureTrustline(){
 return fetch(HORIZON+'/accounts/'+wallet.publicKey()).then(function(r){if(!r.ok)throw new Error('horizon');return r.json()}).then(function(a){
  var has=a.balances.some(function(b){return b.asset_code==='USDC'&&b.asset_issuer===USDC_ISSUER});
  if(has)return null;
  var server=new StellarSdk.Horizon.Server(HORIZON);
  return server.loadAccount(wallet.publicKey()).then(function(acct){
   var tx=new StellarSdk.TransactionBuilder(acct,{fee:'100',networkPassphrase:StellarSdk.Networks.TESTNET}).addOperation(StellarSdk.Operation.changeTrust({asset:new StellarSdk.Asset('USDC',USDC_ISSUER)})).setTimeout(60).build();
   tx.sign(wallet); return server.submitTransaction(tx);
  }).then(function(res){return res.hash});
 });
}
$('swapBtn').onclick=function(){
 hideErr('swapErr');$('swapReceipt').style.display='none';
 var amt=parseFloat($('swapAmt').value)||0;
 var steps=[['USDC trustline','Your wallet must hold a USDC trustline before the router can deliver USDC — added via Horizon if missing'],['Live quote','get_amounts_out on the Soroswap router for the XLM → USDC path'],['Approve the router','approve() on the XLM asset contract lets the router spend your XLM for this swap'],['Swap','swap_exact_tokens_for_tokens on the Soroswap router — conversion and delivery in one transaction'],['Confirmed on-chain','USDC lands in your wallet in the same ledger close; verify by hash']];
 if(!wallet){showErr('swapErr','No wallet yet. Create & fund a testnet wallet in step 1 first.');return}
 if(!sdkReady()){showErr('swapErr','The Stellar SDK could not be loaded. Reload the page and try again.');return}
 if(amt<=0){showErr('swapErr','Enter an amount of XLM above zero.');return}
 var states=['active','','','',''];renderSteps($('swapSteps'),steps,states);$('swapBtn').disabled=true;
 var trustHash=null, approveHash=null;
 ensureTrustline().then(function(h){
  trustHash=h; states=['done','active','','',''];renderSteps($('swapSteps'),steps,states);
  return getQuote();
 }).then(function(out){
  var minOut=out*995n/1000n; states=['done','done','active','',''];renderSteps($('swapSteps'),steps,states);
  return rpcServer().getLatestLedger().then(function(latest){
   return invokeContract(XLM_SAC,'approve',[addrScVal(wallet.publicKey()),addrScVal(SOROSWAP_ROUTER),i128ScVal(stroops(amt)),StellarSdk.nativeToScVal(latest.sequence+100000,{type:'u32'})]);
  }).then(function(ap){approveHash=ap.hash; return minOut});
 }).then(function(minOut){
  states=['done','done','done','active',''];renderSteps($('swapSteps'),steps,states);
  var deadline=BigInt(Math.floor(Date.now()/1000)+3600);
  return invokeContract(SOROSWAP_ROUTER,'swap_exact_tokens_for_tokens',[i128ScVal(stroops(amt)),i128ScVal(minOut),swapPath(),addrScVal(wallet.publicKey()),StellarSdk.nativeToScVal(deadline,{type:'u64'})]).then(function(res){return {res:res,minOut:minOut}});
 }).then(function(out2){
  renderSteps($('swapSteps'),steps,['done','done','done','done','done']);
  var got=''; try{var rv=StellarSdk.scValToNative(out2.res.returnValue); if(rv&&rv.length)got=' You received '+fromStroops(rv[rv.length-1])+' USDC.'}catch(e){}
  $('swapReceipt').style.display='block';
  $('swapReceipt').innerHTML='<b>✓ Real swap confirmed on testnet</b><br>Swapped '+amt+' XLM for USDC through the Soroswap router.'+got+'<br>Swap hash: <a class="mono" target="_blank" rel="noopener" href="https://stellar.expert/explorer/testnet/tx/'+out2.res.hash+'">'+out2.res.hash+'</a>'+(approveHash?'<br><span class="sub">Approve hash: <a class="mono" target="_blank" rel="noopener" href="https://stellar.expert/explorer/testnet/tx/'+approveHash+'">'+approveHash+'</a></span>':'')+(trustHash?'<br><span class="sub">Trustline hash: <a class="mono" target="_blank" rel="noopener" href="https://stellar.expert/explorer/testnet/tx/'+trustHash+'">'+trustHash+'</a></span>':'');
  return refreshBalances();
 }).catch(function(e){
  var idx=states.indexOf('active'); if(idx>=0)states[idx]='failed';
  renderSteps($('swapSteps'),steps,states);
  showErr('swapErr','The swap did not complete. '+(e&&e.message?e.message:netErr('The swap'))+' If an earlier step (trustline or approve) already landed, its transaction is real and visible on your account — no step is ever simulated.');
 }).finally(function(){$('swapBtn').disabled=false});
};

// CASH OUT — real balance check; the payout itself is completed with MoneyGram.
$('cashCheckBtn').onclick=function(){
 hideErr('cashErr');$('cashReceipt').style.display='none';
 if(!wallet){showErr('cashErr','No wallet yet. Create & fund a testnet wallet in step 1 first — balances are read live from your real account.');return}
 $('cashCheckBtn').disabled=true;
 refreshBalances().then(function(){
  $('cashReceipt').style.display='block';
  $('cashReceipt').innerHTML='<b>Balance read live from Horizon testnet</b><br><span class="sub">USDC balance: '+$('cashUsdc').textContent+'. To turn USDC into cash, continue to MoneyGram — MoneyGram Access accepts USDC on Stellar for cash pickup. Their quote at the time of the transaction sets the fee and payout.</span>';
 }).catch(function(){showErr('cashErr',netErr('The balance check'))}).finally(function(){$('cashCheckBtn').disabled=false});
};

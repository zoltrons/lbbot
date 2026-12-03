/*! Bundle of @skyra/discord-components-core 4.0.2 with lit 3.3.3, lit-html, lit-element,
 * @lit/reactive-element and @lit/context, for the demo on the lbbot site.
 * Only the components the demo uses, so the page loads half the code.
 * Rebuild: in an empty folder, npm i @skyra/discord-components-core@4.0.2, write entry.js with one line per tag
 * the demo uses, import "@skyra/discord-components-core/discord-<tag>.js"; for messages, message, embed,
 * embed-description, embed-footer, command, button, attachments and action-row,
 * then  bun build entry.js --minify --outfile site/discord-components.js  and put this comment back on top.
 *
 * @skyra/discord-components-core:
 * # The MIT License (MIT)
 *
 * Copyright © `2020` `Aura Román, Jeroen Claassens`
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy of
 * this software and associated documentation files (the “Software”), to deal in
 * the Software without restriction, including without limitation the rights to
 * use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
 * the Software, and to permit persons to whom the Software is furnished to do so,
 * subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
 * FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
 * COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
 * IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
 * CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 *
 * lit, lit-html, lit-element, @lit/reactive-element, @lit/context:
 * BSD 3-Clause License
 *
 * Copyright (c) 2017 Google LLC. All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are met:
 *
 * 1. Redistributions of source code must retain the above copyright notice, this
 *    list of conditions and the following disclaimer.
 *
 * 2. Redistributions in binary form must reproduce the above copyright notice,
 *    this list of conditions and the following disclaimer in the documentation
 *    and/or other materials provided with the distribution.
 *
 * 3. Neither the name of the copyright holder nor the names of its
 *    contributors may be used to endorse or promote products derived from
 *    this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
 * AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
 * DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
 * SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
 * CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
 * OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
 * OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
class ht extends Event{constructor(e,i,s,t){super("context-request",{bubbles:!0,composed:!0});this.context=e,this.contextTarget=i,this.callback=s,this.subscribe=t??!1}}function kt(e){return e}class Ct{constructor(e,i,s,t){if(this.subscribe=!1,this.provided=!1,this.value=void 0,this._callback=(a,c)=>{if(this.unsubscribe){if(this.unsubscribe!==c)this.provided=!1,this.unsubscribe();if(!this.subscribe)this.unsubscribe()}if(this.value=a,this.host.requestUpdate(),!this.provided||this.subscribe){if(this.provided=!0,this.callback)this.callback(a,c)}this.unsubscribe=c},this.host=e,i.context!==void 0){let a=i;this.context=a.context,this.callback=a.callback,this.subscribe=a.subscribe??!1}else this.context=i,this.callback=s,this.subscribe=t??!1;this.host.addController(this)}hostConnected(){this.dispatchRequest()}hostDisconnected(){if(this.unsubscribe)this.unsubscribe(),this.unsubscribe=void 0}dispatchRequest(){this.host.dispatchEvent(new ht(this.context,this.host,this._callback,this.subscribe))}}class wi{get value(){return this._value}set value(e){this.setValue(e)}setValue(e,i=!1){let s=i||!Object.is(e,this._value);if(this._value=e,s)this.updateObservers()}constructor(e){if(this.subscriptions=new Map,this.updateObservers=()=>{for(let[i,{disposer:s}]of this.subscriptions)i(this._value,s)},e!==void 0)this.value=e}addCallback(e,i,s){if(!s){e(this.value);return}if(!this.subscriptions.has(e))this.subscriptions.set(e,{disposer:()=>{this.subscriptions.delete(e)},consumerHost:i});let{disposer:t}=this.subscriptions.get(e);e(this.value,t)}clearCallbacks(){this.subscriptions.clear()}}class ps extends Event{constructor(e,i){super("context-provider",{bubbles:!0,composed:!0});this.context=e,this.contextTarget=i}}class Tt extends wi{constructor(e,i,s){super(i.context!==void 0?i.initialValue:s);if(this.onContextRequest=(t)=>{if(t.context!==this.context)return;let a=t.contextTarget??t.composedPath()[0];if(a===this.host)return;t.stopPropagation(),this.addCallback(t.callback,a,t.subscribe)},this.onProviderRequest=(t)=>{if(t.context!==this.context)return;if((t.contextTarget??t.composedPath()[0])===this.host)return;let c=new Set;for(let[r,{consumerHost:l}]of this.subscriptions){if(c.has(r))continue;c.add(r),l.dispatchEvent(new ht(this.context,l,r,!0))}t.stopPropagation()},this.host=e,i.context!==void 0)this.context=i.context;else this.context=i;this.attachListeners(),this.host.addController?.(this)}attachListeners(){this.host.addEventListener("context-request",this.onContextRequest),this.host.addEventListener("context-provider",this.onProviderRequest)}hostConnected(){this.host.dispatchEvent(new ps(this.context,this.host))}}function Et({context:e}){return(i,s)=>{let t=new WeakMap;if(typeof s==="object")return{get(){return i.get.call(this)},set(a){return t.get(this).setValue(a),i.set.call(this,a)},init(a){return t.set(this,new Tt(this,{context:e,initialValue:a})),a}};else{i.constructor.addInitializer((r)=>{t.set(r,new Tt(r,{context:e}))});let a=Object.getOwnPropertyDescriptor(i,s),c;if(a===void 0){let r=new WeakMap;c={get(){return r.get(this)},set(l){t.get(this).setValue(l),r.set(this,l)},configurable:!0,enumerable:!0}}else{let r=a.set;c={...a,set(l){t.get(this).setValue(l),r?.call(this,l)}}}Object.defineProperty(i,s,c);return}}}function ne({context:e,subscribe:i}){return(s,t)=>{if(typeof t==="object")t.addInitializer(function(){new Ct(this,{context:e,callback:(a)=>{s.set.call(this,a)},subscribe:i})});else s.constructor.addInitializer((a)=>{new Ct(a,{context:e,callback:(c)=>{a[t]=c},subscribe:i})})}}var Wt=globalThis,Hi=Wt.ShadowRoot&&(Wt.ShadyCSS===void 0||Wt.ShadyCSS.nativeShadow)&&"adoptedStyleSheets"in Document.prototype&&"replace"in CSSStyleSheet.prototype,$i=Symbol(),vs=new WeakMap;class ki{constructor(e,i,s){if(this._$cssResult$=!0,s!==$i)throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");this.cssText=e,this._strings=i}get styleSheet(){let e=this._styleSheet,i=this._strings;if(Hi&&e===void 0){let s=i!==void 0&&i.length===1;if(s)e=vs.get(i);if(e===void 0){if((this._styleSheet=e=new CSSStyleSheet).replaceSync(this.cssText),s)vs.set(i,e)}}return e}toString(){return this.cssText}}var Xs=(e)=>{if(e._$cssResult$===!0)return e.cssText;else if(typeof e==="number")return e;else throw Error(`Value passed to 'css' function must be a 'css' function result: ${e}. Use 'unsafeCSS' to pass non-literal values, but take care to ensure page security.`)},Gs=(e)=>new ki(typeof e==="string"?e:String(e),void 0,$i),te=(e,...i)=>{let s=e.length===1?e[0]:i.reduce((t,a,c)=>t+Xs(a)+e[c+1],e[0]);return new ki(s,e,$i)},us=(e,i)=>{if(Hi)e.adoptedStyleSheets=i.map((s)=>s instanceof CSSStyleSheet?s:s.styleSheet);else for(let s of i){let t=document.createElement("style"),a=Wt.litNonce;if(a!==void 0)t.setAttribute("nonce",a);t.textContent=s.cssText,e.appendChild(t)}},Js=(e)=>{let i="";for(let s of e.cssRules)i+=s.cssText;return Gs(i)},Ci=Hi?(e)=>e:(e)=>e instanceof CSSStyleSheet?Js(e):e;var{is:Qs,defineProperty:ea,getOwnPropertyDescriptor:gs,getOwnPropertyNames:ta,getOwnPropertySymbols:ia,getPrototypeOf:_s}=Object,sa=!1,we=globalThis;if(sa)we.customElements??=customElements;var ke=!0,De,zs=we.trustedTypes,aa=zs?zs.emptyScript:"",ys=ke?we.reactiveElementPolyfillSupportDevMode:we.reactiveElementPolyfillSupport;if(ke)we.litIssuedWarnings??=new Set,De=(e,i)=>{if(i+=` See https://lit.dev/msg/${e} for more information.`,!we.litIssuedWarnings.has(i)&&!we.litIssuedWarnings.has(e))console.warn(i),we.litIssuedWarnings.add(i)},queueMicrotask(()=>{if(De("dev-mode","Lit is in dev mode. Not recommended for production!"),we.ShadyDOM?.inUse&&ys===void 0)De("polyfill-support-missing","Shadow DOM is being polyfilled via `ShadyDOM` but the `polyfill-support` module has not been loaded.")});var ra=ke?(e)=>{if(!we.emitLitDebugLogEvents)return;we.dispatchEvent(new CustomEvent("lit-debug",{detail:e}))}:void 0,gt=(e,i)=>e,Vt={toAttribute(e,i){switch(i){case Boolean:e=e?aa:null;break;case Object:case Array:e=e==null?e:JSON.stringify(e);break}return e},fromAttribute(e,i){let s=e;switch(i){case Boolean:s=e!==null;break;case Number:s=e===null?null:Number(e);break;case Object:case Array:try{s=JSON.parse(e)}catch(t){s=null}break}return s}},qt=(e,i)=>!Qs(e,i),bs={attribute:!0,type:String,converter:Vt,reflect:!1,useDefault:!1,hasChanged:qt};Symbol.metadata??=Symbol("metadata");we.litPropertyMetadata??=new WeakMap;class Ce extends HTMLElement{static addInitializer(e){this.__prepare(),(this._initializers??=[]).push(e)}static get observedAttributes(){return this.finalize(),this.__attributeToPropertyMap&&[...this.__attributeToPropertyMap.keys()]}static createProperty(e,i=bs){if(i.state)i.attribute=!1;if(this.__prepare(),this.prototype.hasOwnProperty(e))i=Object.create(i),i.wrapped=!0;if(this.elementProperties.set(e,i),!i.noAccessor){let s=ke?Symbol.for(`${String(e)} (@property() cache)`):Symbol(),t=this.getPropertyDescriptor(e,s,i);if(t!==void 0)ea(this.prototype,e,t)}}static getPropertyDescriptor(e,i,s){let{get:t,set:a}=gs(this.prototype,e)??{get(){return this[i]},set(c){this[i]=c}};if(ke&&t==null){if("value"in(gs(this.prototype,e)??{}))throw Error(`Field ${JSON.stringify(String(e))} on ${this.name} was declared as a reactive property but it's actually declared as a value on the prototype. Usually this is due to using @property or @state on a method.`);De("reactive-property-without-getter",`Field ${JSON.stringify(String(e))} on ${this.name} was declared as a reactive property but it does not have a getter. This will be an error in a future version of Lit.`)}return{get:t,set(c){let r=t?.call(this);a?.call(this,c),this.requestUpdate(e,r,s)},configurable:!0,enumerable:!0}}static getPropertyOptions(e){return this.elementProperties.get(e)??bs}static __prepare(){if(this.hasOwnProperty(gt("elementProperties",this)))return;let e=_s(this);if(e.finalize(),e._initializers!==void 0)this._initializers=[...e._initializers];this.elementProperties=new Map(e.elementProperties)}static finalize(){if(this.hasOwnProperty(gt("finalized",this)))return;if(this.finalized=!0,this.__prepare(),this.hasOwnProperty(gt("properties",this))){let i=this.properties,s=[...ta(i),...ia(i)];for(let t of s)this.createProperty(t,i[t])}let e=this[Symbol.metadata];if(e!==null){let i=litPropertyMetadata.get(e);if(i!==void 0)for(let[s,t]of i)this.elementProperties.set(s,t)}this.__attributeToPropertyMap=new Map;for(let[i,s]of this.elementProperties){let t=this.__attributeNameForProperty(i,s);if(t!==void 0)this.__attributeToPropertyMap.set(t,i)}if(this.elementStyles=this.finalizeStyles(this.styles),ke){if(this.hasOwnProperty("createProperty"))De("no-override-create-property","Overriding ReactiveElement.createProperty() is deprecated. The override will not be called with standard decorators");if(this.hasOwnProperty("getPropertyDescriptor"))De("no-override-get-property-descriptor","Overriding ReactiveElement.getPropertyDescriptor() is deprecated. The override will not be called with standard decorators")}}static finalizeStyles(e){let i=[];if(Array.isArray(e)){let s=new Set(e.flat(1/0).reverse());for(let t of s)i.unshift(Ci(t))}else if(e!==void 0)i.push(Ci(e));return i}static __attributeNameForProperty(e,i){let s=i.attribute;return s===!1?void 0:typeof s==="string"?s:typeof e==="string"?e.toLowerCase():void 0}constructor(){super();this.__instanceProperties=void 0,this.isUpdatePending=!1,this.hasUpdated=!1,this.__reflectingProperty=null,this.__initialize()}__initialize(){this.__updatePromise=new Promise((e)=>this.enableUpdating=e),this._$changedProperties=new Map,this.__saveInstanceProperties(),this.requestUpdate(),this.constructor._initializers?.forEach((e)=>e(this))}addController(e){if((this.__controllers??=new Set).add(e),this.renderRoot!==void 0&&this.isConnected)e.hostConnected?.()}removeController(e){this.__controllers?.delete(e)}__saveInstanceProperties(){let e=new Map,i=this.constructor.elementProperties;for(let s of i.keys())if(this.hasOwnProperty(s))e.set(s,this[s]),delete this[s];if(e.size>0)this.__instanceProperties=e}createRenderRoot(){let e=this.shadowRoot??this.attachShadow(this.constructor.shadowRootOptions);return us(e,this.constructor.elementStyles),e}connectedCallback(){this.renderRoot??=this.createRenderRoot(),this.enableUpdating(!0),this.__controllers?.forEach((e)=>e.hostConnected?.())}enableUpdating(e){}disconnectedCallback(){this.__controllers?.forEach((e)=>e.hostDisconnected?.())}attributeChangedCallback(e,i,s){this._$attributeToProperty(e,s)}__propertyToAttribute(e,i){let t=this.constructor.elementProperties.get(e),a=this.constructor.__attributeNameForProperty(e,t);if(a!==void 0&&t.reflect===!0){let r=(t.converter?.toAttribute!==void 0?t.converter:Vt).toAttribute(i,t.type);if(ke&&this.constructor.enabledWarnings.includes("migration")&&r===void 0)De("undefined-attribute-value",`The attribute value for the ${e} property is undefined on element ${this.localName}. The attribute will be removed, but in the previous version of \`ReactiveElement\`, the attribute would not have changed.`);if(this.__reflectingProperty=e,r==null)this.removeAttribute(a);else this.setAttribute(a,r);this.__reflectingProperty=null}}_$attributeToProperty(e,i){let s=this.constructor,t=s.__attributeToPropertyMap.get(e);if(t!==void 0&&this.__reflectingProperty!==t){let a=s.getPropertyOptions(t),c=typeof a.converter==="function"?{fromAttribute:a.converter}:a.converter?.fromAttribute!==void 0?a.converter:Vt;this.__reflectingProperty=t;let r=c.fromAttribute(i,a.type);this[t]=r??this.__defaultValues?.get(t)??r,this.__reflectingProperty=null}}requestUpdate(e,i,s,t=!1,a){if(e!==void 0){if(ke&&e instanceof Event)De("","The requestUpdate() method was called with an Event as the property name. This is probably a mistake caused by binding this.requestUpdate as an event listener. Instead bind a function that will call it with no arguments: () => this.requestUpdate()");let c=this.constructor;if(t===!1)a=this[e];if(s??=c.getPropertyOptions(e),(s.hasChanged??qt)(a,i)||s.useDefault&&s.reflect&&a===this.__defaultValues?.get(e)&&!this.hasAttribute(c.__attributeNameForProperty(e,s)))this._$changeProperty(e,i,s);else return}if(this.isUpdatePending===!1)this.__updatePromise=this.__enqueueUpdate()}_$changeProperty(e,i,{useDefault:s,reflect:t,wrapped:a},c){if(s&&!(this.__defaultValues??=new Map).has(e)){if(this.__defaultValues.set(e,c??i??this[e]),a!==!0||c!==void 0)return}if(!this._$changedProperties.has(e)){if(!this.hasUpdated&&!s)i=void 0;this._$changedProperties.set(e,i)}if(t===!0&&this.__reflectingProperty!==e)(this.__reflectingProperties??=new Set).add(e)}async __enqueueUpdate(){this.isUpdatePending=!0;try{await this.__updatePromise}catch(i){Promise.reject(i)}let e=this.scheduleUpdate();if(e!=null)await e;return!this.isUpdatePending}scheduleUpdate(){let e=this.performUpdate();if(ke&&this.constructor.enabledWarnings.includes("async-perform-update")&&typeof e?.then==="function")De("async-perform-update",`Element ${this.localName} returned a Promise from performUpdate(). This behavior is deprecated and will be removed in a future version of ReactiveElement.`);return e}performUpdate(){if(!this.isUpdatePending)return;if(ra?.({kind:"update"}),!this.hasUpdated){if(this.renderRoot??=this.createRenderRoot(),ke){let a=[...this.constructor.elementProperties.keys()].filter((c)=>this.hasOwnProperty(c)&&(c in _s(this)));if(a.length)throw Error(`The following properties on element ${this.localName} will not trigger updates as expected because they are set using class fields: ${a.join(", ")}. Native class fields and some compiled output will overwrite accessors used for detecting changes. See https://lit.dev/msg/class-field-shadowing for more information.`)}if(this.__instanceProperties){for(let[t,a]of this.__instanceProperties)this[t]=a;this.__instanceProperties=void 0}let s=this.constructor.elementProperties;if(s.size>0)for(let[t,a]of s){let{wrapped:c}=a,r=this[t];if(c===!0&&!this._$changedProperties.has(t)&&r!==void 0)this._$changeProperty(t,void 0,a,r)}}let e=!1,i=this._$changedProperties;try{if(e=this.shouldUpdate(i),e)this.willUpdate(i),this.__controllers?.forEach((s)=>s.hostUpdate?.()),this.update(i);else this.__markUpdated()}catch(s){throw e=!1,this.__markUpdated(),s}if(e)this._$didUpdate(i)}willUpdate(e){}_$didUpdate(e){if(this.__controllers?.forEach((i)=>i.hostUpdated?.()),!this.hasUpdated)this.hasUpdated=!0,this.firstUpdated(e);if(this.updated(e),ke&&this.isUpdatePending&&this.constructor.enabledWarnings.includes("change-in-update"))De("change-in-update",`Element ${this.localName} scheduled an update (generally because a property was set) after an update completed, causing a new update to be scheduled. This is inefficient and should be avoided unless the next update can only be scheduled as a side effect of the previous update.`)}__markUpdated(){this._$changedProperties=new Map,this.isUpdatePending=!1}get updateComplete(){return this.getUpdateComplete()}getUpdateComplete(){return this.__updatePromise}shouldUpdate(e){return!0}update(e){this.__reflectingProperties&&=this.__reflectingProperties.forEach((i)=>this.__propertyToAttribute(i,this[i])),this.__markUpdated()}updated(e){}firstUpdated(e){}}Ce.elementStyles=[];Ce.shadowRootOptions={mode:"open"};Ce[gt("elementProperties",Ce)]=new Map;Ce[gt("finalized",Ce)]=new Map;ys?.({ReactiveElement:Ce});if(ke){Ce.enabledWarnings=["change-in-update","async-perform-update"];let e=function(i){if(!i.hasOwnProperty(gt("enabledWarnings",i)))i.enabledWarnings=i.enabledWarnings.slice()};Ce.enableWarning=function(i){if(e(this),!this.enabledWarnings.includes(i))this.enabledWarnings.push(i)},Ce.disableWarning=function(i){e(this);let s=this.enabledWarnings.indexOf(i);if(s>=0)this.enabledWarnings.splice(s,1)}}(we.reactiveElementVersions??=[]).push("2.1.2");if(ke&&we.reactiveElementVersions.length>1)queueMicrotask(()=>{De("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var Te=globalThis,X=(e)=>{if(!Te.emitLitDebugLogEvents)return;Te.dispatchEvent(new CustomEvent("lit-debug",{detail:e}))},oa=0,It;Te.litIssuedWarnings??=new Set,It=(e,i)=>{if(i+=e?` See https://lit.dev/msg/${e} for more information.`:"",!Te.litIssuedWarnings.has(i)&&!Te.litIssuedWarnings.has(e))console.warn(i),Te.litIssuedWarnings.add(i)},queueMicrotask(()=>{It("dev-mode","Lit is in dev mode. Not recommended for production!")});var Ie=Te.ShadyDOM?.inUse&&Te.ShadyDOM?.noPatch===!0?Te.ShadyDOM.wrap:(e)=>e,Zt=Te.trustedTypes,xs=Zt?Zt.createPolicy("lit-html",{createHTML:(e)=>e}):void 0,na=(e)=>e,Gt=(e,i,s)=>na,ha=(e)=>{if(dt!==Gt)throw Error("Attempted to overwrite existing lit-html security policy. setSanitizeDOMValueFactory should be called at most once.");dt=e},la=()=>{dt=Gt},Di=(e,i,s)=>dt(e,i,s),Ii="$lit$",Ue=`lit$${Math.random().toFixed(9).slice(2)}$`,Ai="?"+Ue,ca=`<${Ai}>`,ct=document,At=()=>ct.createComment(""),Pt=(e)=>e===null||typeof e!="object"&&typeof e!="function",Pi=Array.isArray,Ts=(e)=>Pi(e)||typeof e?.[Symbol.iterator]==="function",Ti=`[ 	
\f\r]`,da=`[^ 	
\f\r"'\`<>=]`,ma=`[^\\s"'>=/]`,St=/<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g,Ms=1,Ei=2,fa=3,ws=/-->/g,Hs=/>/g,ot=new RegExp(`>|${Ti}(?:(${ma}+)(${Ti}*=${Ti}*(?:${da}|("|')|))|$)`,"g"),pa=0,$s=1,va=2,ks=3,Vi=/'/g,Si=/"/g,Es=/^(?:script|style|textarea|title)$/i,Vs=1,Yt=2,Kt=3,Oi=1,Xt=2,ua=3,ga=4,_a=5,ji=6,za=7,Ni=(e)=>(i,...s)=>{if(i.some((t)=>t===void 0))console.warn(`Some template strings are undefined.
This is probably caused by illegal octal escape sequences.`);if(s.some((t)=>t?._$litStatic$))It("",`Static values 'literal' or 'unsafeStatic' cannot be used as values to non-static templates.
Please use the static 'html' tag function. See https://lit.dev/docs/templates/expressions/#static-expressions`);return{["_$litType$"]:e,strings:i,values:s}},n=Ni(Vs),T=Ni(Yt),io=Ni(Kt),Ae=Symbol.for("lit-noChange"),re=Symbol.for("lit-nothing"),Cs=new WeakMap,lt=ct.createTreeWalker(ct,129),dt=Gt;function Ss(e,i){if(!Pi(e)||!e.hasOwnProperty("raw")){let s="invalid template strings array";throw s=`
          Internal Error: expected template strings to be an array
          with a 'raw' field. Faking a template strings array by
          calling html or svg like an ordinary function is effectively
          the same as calling unsafeHtml and can lead to major security
          issues, e.g. opening your code up to XSS attacks.
          If you're using the html or svg tagged template functions normally
          and still seeing this error, please file a bug at
          https://github.com/lit/lit/issues/new?template=bug_report.md
          and include information about your build tooling, if any.
        `.trim().replace(/\n */g,`
`),Error(s)}return xs!==void 0?xs.createHTML(i):i}var Ds=(e,i)=>{let s=e.length-1,t=[],a=i===Yt?"<svg>":i===Kt?"<math>":"",c,r=St;for(let y=0;y<s;y++){let _=e[y],h=-1,o,H=0,g;while(H<_.length){if(r.lastIndex=H,g=r.exec(_),g===null)break;if(H=r.lastIndex,r===St){if(g[Ms]==="!--")r=ws;else if(g[Ms]!==void 0)r=Hs;else if(g[Ei]!==void 0){if(Es.test(g[Ei]))c=new RegExp(`</${g[Ei]}`,"g");r=ot}else if(g[fa]!==void 0)throw Error("Bindings in tag names are not supported. Please use static templates instead. See https://lit.dev/docs/templates/expressions/#static-expressions")}else if(r===ot)if(g[pa]===">")r=c??St,h=-1;else if(g[$s]===void 0)h=-2;else h=r.lastIndex-g[va].length,o=g[$s],r=g[ks]===void 0?ot:g[ks]==='"'?Si:Vi;else if(r===Si||r===Vi)r=ot;else if(r===ws||r===Hs)r=St;else r=ot,c=void 0}console.assert(h===-1||r===ot||r===Vi||r===Si,"unexpected parse state B");let b=r===ot&&e[y+1].startsWith("/>")?" ":"";a+=r===St?_+ca:h>=0?(t.push(o),_.slice(0,h)+Ii+_.slice(h))+Ue+b:_+Ue+(h===-2?y:b)}let l=a+(e[s]||"<?>")+(i===Yt?"</svg>":i===Kt?"</math>":"");return[Ss(e,l),t]};class Ot{constructor({strings:e,["_$litType$"]:i},s){this.parts=[];let t,a=0,c=0,r=e.length-1,l=this.parts,[y,_]=Ds(e,i);if(this.el=Ot.createElement(y,s),lt.currentNode=this.el.content,i===Yt||i===Kt){let h=this.el.content.firstChild;h.replaceWith(...h.childNodes)}while((t=lt.nextNode())!==null&&l.length<r){if(t.nodeType===1){{let h=t.localName;if(/^(?:textarea|template)$/i.test(h)&&t.innerHTML.includes(Ue)){let o=`Expressions are not supported inside \`${h}\` elements. See https://lit.dev/msg/expression-in-${h} for more information.`;if(h==="template")throw Error(o);else It("",o)}}if(t.hasAttributes()){for(let h of t.getAttributeNames())if(h.endsWith(Ii)){let o=_[c++],g=t.getAttribute(h).split(Ue),b=/([.?@])?(.*)/.exec(o);l.push({type:Oi,index:a,name:b[2],strings:g,ctor:b[1]==="."?Ri:b[1]==="?"?Ui:b[1]==="@"?Li:zt}),t.removeAttribute(h)}else if(h.startsWith(Ue))l.push({type:ji,index:a}),t.removeAttribute(h)}if(Es.test(t.tagName)){let h=t.textContent.split(Ue),o=h.length-1;if(o>0){t.textContent=Zt?Zt.emptyScript:"";for(let H=0;H<o;H++)t.append(h[H],At()),lt.nextNode(),l.push({type:Xt,index:++a});t.append(h[o],At())}}}else if(t.nodeType===8)if(t.data===Ai)l.push({type:Xt,index:a});else{let o=-1;while((o=t.data.indexOf(Ue,o+1))!==-1)l.push({type:za,index:a}),o+=Ue.length-1}a++}if(_.length!==c)throw Error('Detected duplicate attribute bindings. This occurs if your template has duplicate attributes on an element tag. For example "<input ?disabled=${true} ?disabled=${false}>" contains a duplicate "disabled" attribute. The error was detected in the following template: \n`'+e.join("${...}")+"`");X&&X({kind:"template prep",template:this,clonableTemplate:this.el,parts:this.parts,strings:e})}static createElement(e,i){let s=ct.createElement("template");return s.innerHTML=e,s}}function mt(e,i,s=e,t){if(i===Ae)return i;let a=t!==void 0?s.__directives?.[t]:s.__directive,c=Pt(i)?void 0:i._$litDirective$;if(a?.constructor!==c){if(a?._$notifyDirectiveConnectionChanged?.(!1),c===void 0)a=void 0;else a=new c(e),a._$initialize(e,s,t);if(t!==void 0)(s.__directives??=[])[t]=a;else s.__directive=a}if(a!==void 0)i=mt(e,a._$resolve(e,i.values),a,t);return i}class Bi{constructor(e,i){this._$parts=[],this._$disconnectableChildren=void 0,this._$template=e,this._$parent=i}get parentNode(){return this._$parent.parentNode}get _$isConnected(){return this._$parent._$isConnected}_clone(e){let{el:{content:i},parts:s}=this._$template,t=(e?.creationScope??ct).importNode(i,!0);lt.currentNode=t;let a=lt.nextNode(),c=0,r=0,l=s[0];while(l!==void 0){if(c===l.index){let y;if(l.type===Xt)y=new _t(a,a.nextSibling,this,e);else if(l.type===Oi)y=new l.ctor(a,l.name,l.strings,this,e);else if(l.type===ji)y=new Fi(a,this,e);this._$parts.push(y),l=s[++r]}if(c!==l?.index)a=lt.nextNode(),c++}return lt.currentNode=ct,t}_update(e){let i=0;for(let s of this._$parts){if(s!==void 0)if(X&&X({kind:"set part",part:s,value:e[i],valueIndex:i,values:e,templateInstance:this}),s.strings!==void 0)s._$setValue(e,s,i),i+=s.strings.length-2;else s._$setValue(e[i]);i++}}}class _t{get _$isConnected(){return this._$parent?._$isConnected??this.__isConnected}constructor(e,i,s,t){this.type=Xt,this._$committedValue=re,this._$disconnectableChildren=void 0,this._$startNode=e,this._$endNode=i,this._$parent=s,this.options=t,this.__isConnected=t?.isConnected??!0,this._textSanitizer=void 0}get parentNode(){let e=Ie(this._$startNode).parentNode,i=this._$parent;if(i!==void 0&&e?.nodeType===11)e=i.parentNode;return e}get startNode(){return this._$startNode}get endNode(){return this._$endNode}_$setValue(e,i=this){if(this.parentNode===null)throw Error("This `ChildPart` has no `parentNode` and therefore cannot accept a value. This likely means the element containing the part was manipulated in an unsupported way outside of Lit's control such that the part's marker nodes were ejected from DOM. For example, setting the element's `innerHTML` or `textContent` can do this.");if(e=mt(this,e,i),Pt(e)){if(e===re||e==null||e===""){if(this._$committedValue!==re)X&&X({kind:"commit nothing to child",start:this._$startNode,end:this._$endNode,parent:this._$parent,options:this.options}),this._$clear();this._$committedValue=re}else if(e!==this._$committedValue&&e!==Ae)this._commitText(e)}else if(e._$litType$!==void 0)this._commitTemplateResult(e);else if(e.nodeType!==void 0){if(this.options?.host===e){this._commitText("[probable mistake: rendered a template's host in itself (commonly caused by writing ${this} in a template]"),console.warn("Attempted to render the template host",e,"inside itself. This is almost always a mistake, and in dev mode ","we render some warning text. In production however, we'll ","render it, which will usually result in an error, and sometimes ","in the element disappearing from the DOM.");return}this._commitNode(e)}else if(Ts(e))this._commitIterable(e);else this._commitText(e)}_insert(e){return Ie(Ie(this._$startNode).parentNode).insertBefore(e,this._$endNode)}_commitNode(e){if(this._$committedValue!==e){if(this._$clear(),dt!==Gt){let i=this._$startNode.parentNode?.nodeName;if(i==="STYLE"||i==="SCRIPT"){let s="Forbidden";if(i==="STYLE")s="Lit does not support binding inside style nodes. This is a security risk, as style injection attacks can exfiltrate data and spoof UIs. Consider instead using css`...` literals to compose styles, and do dynamic styling with css custom properties, ::parts, <slot>s, and by mutating the DOM rather than stylesheets.";else s="Lit does not support binding inside script nodes. This is a security risk, as it could allow arbitrary code execution.";throw Error(s)}}X&&X({kind:"commit node",start:this._$startNode,parent:this._$parent,value:e,options:this.options}),this._$committedValue=this._insert(e)}}_commitText(e){if(this._$committedValue!==re&&Pt(this._$committedValue)){let i=Ie(this._$startNode).nextSibling;if(this._textSanitizer===void 0)this._textSanitizer=Di(i,"data","property");e=this._textSanitizer(e),X&&X({kind:"commit text",node:i,value:e,options:this.options}),i.data=e}else{let i=ct.createTextNode("");if(this._commitNode(i),this._textSanitizer===void 0)this._textSanitizer=Di(i,"data","property");e=this._textSanitizer(e),X&&X({kind:"commit text",node:i,value:e,options:this.options}),i.data=e}this._$committedValue=e}_commitTemplateResult(e){let{values:i,["_$litType$"]:s}=e,t=typeof s==="number"?this._$getTemplate(e):(s.el===void 0&&(s.el=Ot.createElement(Ss(s.h,s.h[0]),this.options)),s);if(this._$committedValue?._$template===t)X&&X({kind:"template updating",template:t,instance:this._$committedValue,parts:this._$committedValue._$parts,options:this.options,values:i}),this._$committedValue._update(i);else{let a=new Bi(t,this),c=a._clone(this.options);X&&X({kind:"template instantiated",template:t,instance:a,parts:a._$parts,options:this.options,fragment:c,values:i}),a._update(i),X&&X({kind:"template instantiated and updated",template:t,instance:a,parts:a._$parts,options:this.options,fragment:c,values:i}),this._commitNode(c),this._$committedValue=a}}_$getTemplate(e){let i=Cs.get(e.strings);if(i===void 0)Cs.set(e.strings,i=new Ot(e));return i}_commitIterable(e){if(!Pi(this._$committedValue))this._$committedValue=[],this._$clear();let i=this._$committedValue,s=0,t;for(let a of e){if(s===i.length)i.push(t=new _t(this._insert(At()),this._insert(At()),this,this.options));else t=i[s];t._$setValue(a),s++}if(s<i.length)this._$clear(t&&Ie(t._$endNode).nextSibling,s),i.length=s}_$clear(e=Ie(this._$startNode).nextSibling,i){this._$notifyConnectionChanged?.(!1,!0,i);while(e!==this._$endNode){let s=Ie(e).nextSibling;Ie(e).remove(),e=s}}setConnected(e){if(this._$parent===void 0)this.__isConnected=e,this._$notifyConnectionChanged?.(e);else throw Error("part.setConnected() may only be called on a RootPart returned from render().")}}class zt{get tagName(){return this.element.tagName}get _$isConnected(){return this._$parent._$isConnected}constructor(e,i,s,t,a){if(this.type=Oi,this._$committedValue=re,this._$disconnectableChildren=void 0,this.element=e,this.name=i,this._$parent=t,this.options=a,s.length>2||s[0]!==""||s[1]!=="")this._$committedValue=Array(s.length-1).fill(new String),this.strings=s;else this._$committedValue=re;this._sanitizer=void 0}_$setValue(e,i=this,s,t){let a=this.strings,c=!1;if(a===void 0){if(e=mt(this,e,i,0),c=!Pt(e)||e!==this._$committedValue&&e!==Ae,c)this._$committedValue=e}else{let r=e;e=a[0];let l,y;for(l=0;l<a.length-1;l++){if(y=mt(this,r[s+l],i,l),y===Ae)y=this._$committedValue[l];if(c||=!Pt(y)||y!==this._$committedValue[l],y===re)e=re;else if(e!==re)e+=(y??"")+a[l+1];this._$committedValue[l]=y}}if(c&&!t)this._commitValue(e)}_commitValue(e){if(e===re)Ie(this.element).removeAttribute(this.name);else{if(this._sanitizer===void 0)this._sanitizer=dt(this.element,this.name,"attribute");e=this._sanitizer(e??""),X&&X({kind:"commit attribute",element:this.element,name:this.name,value:e,options:this.options}),Ie(this.element).setAttribute(this.name,e??"")}}}class Ri extends zt{constructor(){super(...arguments);this.type=ua}_commitValue(e){if(this._sanitizer===void 0)this._sanitizer=dt(this.element,this.name,"property");e=this._sanitizer(e),X&&X({kind:"commit property",element:this.element,name:this.name,value:e,options:this.options}),this.element[this.name]=e===re?void 0:e}}class Ui extends zt{constructor(){super(...arguments);this.type=ga}_commitValue(e){X&&X({kind:"commit boolean attribute",element:this.element,name:this.name,value:!!(e&&e!==re),options:this.options}),Ie(this.element).toggleAttribute(this.name,!!e&&e!==re)}}class Li extends zt{constructor(e,i,s,t,a){super(e,i,s,t,a);if(this.type=_a,this.strings!==void 0)throw Error(`A \`<${e.localName}>\` has a \`@${i}=...\` listener with invalid content. Event listeners in templates must have exactly one expression and no surrounding text.`)}_$setValue(e,i=this){if(e=mt(this,e,i,0)??re,e===Ae)return;let s=this._$committedValue,t=e===re&&s!==re||e.capture!==s.capture||e.once!==s.once||e.passive!==s.passive,a=e!==re&&(s===re||t);if(X&&X({kind:"commit event listener",element:this.element,name:this.name,value:e,options:this.options,removeListener:t,addListener:a,oldListener:s}),t)this.element.removeEventListener(this.name,this,s);if(a)this.element.addEventListener(this.name,this,e);this._$committedValue=e}handleEvent(e){if(typeof this._$committedValue==="function")this._$committedValue.call(this.options?.host??this.element,e);else this._$committedValue.handleEvent(e)}}class Fi{constructor(e,i,s){this.element=e,this.type=ji,this._$disconnectableChildren=void 0,this._$parent=i,this.options=s}get _$isConnected(){return this._$parent._$isConnected}_$setValue(e){X&&X({kind:"commit to element binding",element:this.element,value:e,options:this.options}),mt(this,e)}}var Is={_boundAttributeSuffix:Ii,_marker:Ue,_markerMatch:Ai,_HTML_RESULT:Vs,_getTemplateHtml:Ds,_TemplateInstance:Bi,_isIterable:Ts,_resolveDirective:mt,_ChildPart:_t,_AttributePart:zt,_BooleanAttributePart:Ui,_EventPart:Li,_PropertyPart:Ri,_ElementPart:Fi},ba=Te.litHtmlPolyfillSupportDevMode;ba?.(Ot,_t);(Te.litHtmlVersions??=[]).push("3.3.3");if(Te.litHtmlVersions.length>1)queueMicrotask(()=>{It("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var Dt=(e,i,s)=>{if(i==null)throw TypeError(`The container to render into may not be ${i}`);let t=oa++,a=s?.renderBefore??i,c=a._$litPart$;if(X&&X({kind:"begin render",id:t,value:e,container:i,options:s,part:c}),c===void 0){let r=s?.renderBefore??null;a._$litPart$=c=new _t(i.insertBefore(At(),r),r,void 0,s??{})}return c._$setValue(e),X&&X({kind:"end render",id:t,value:e,container:i,options:s,part:c}),c};Dt.setSanitizer=ha,Dt.createSanitizer=Di,Dt._testOnlyClearSanitizerFactoryDoNotCallOrElse=la;var ya=(e,i)=>e,Wi=!0,We=globalThis,As;if(Wi)We.litIssuedWarnings??=new Set,As=(e,i)=>{if(i+=` See https://lit.dev/msg/${e} for more information.`,!We.litIssuedWarnings.has(i)&&!We.litIssuedWarnings.has(e))console.warn(i),We.litIssuedWarnings.add(i)};class G extends Ce{constructor(){super(...arguments);this.renderOptions={host:this},this.__childPart=void 0}createRenderRoot(){let e=super.createRenderRoot();return this.renderOptions.renderBefore??=e.firstChild,e}update(e){let i=this.render();if(!this.hasUpdated)this.renderOptions.isConnected=this.isConnected;super.update(e),this.__childPart=Dt(i,this.renderRoot,this.renderOptions)}connectedCallback(){super.connectedCallback(),this.__childPart?.setConnected(!0)}disconnectedCallback(){super.disconnectedCallback(),this.__childPart?.setConnected(!1)}render(){return Ae}}G._$litElement$=!0;G[ya("finalized",G)]=!0;We.litElementHydrateSupport?.({LitElement:G});var xa=Wi?We.litElementPolyfillSupportDevMode:We.litElementPolyfillSupport;xa?.({LitElement:G});(We.litElementVersions??=[]).push("4.2.2");if(Wi&&We.litElementVersions.length>1)queueMicrotask(()=>{As("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var ie=(e)=>(i,s)=>{if(s!==void 0)s.addInitializer(()=>{customElements.define(e,i)});else customElements.define(e,i)};var Ps=!0,Os;if(Ps)globalThis.litIssuedWarnings??=new Set,Os=(e,i)=>{if(i+=` See https://lit.dev/msg/${e} for more information.`,!globalThis.litIssuedWarnings.has(i)&&!globalThis.litIssuedWarnings.has(e))console.warn(i),globalThis.litIssuedWarnings.add(i)};var Ma=(e,i,s)=>{let t=i.hasOwnProperty(s);return i.constructor.createProperty(s,e),t?Object.getOwnPropertyDescriptor(i,s):void 0},wa={attribute:!0,type:String,converter:Vt,reflect:!1,hasChanged:qt},Ha=(e=wa,i,s)=>{let{kind:t,metadata:a}=s;if(Ps&&a==null)Os("missing-class-metadata",`The class ${i} is missing decorator metadata. This could mean that you're using a compiler that supports decorators but doesn't support decorator metadata, such as TypeScript 5.1. Please update your compiler.`);let c=globalThis.litPropertyMetadata.get(a);if(c===void 0)globalThis.litPropertyMetadata.set(a,c=new Map);if(t==="setter")e=Object.create(e),e.wrapped=!0;if(c.set(s.name,e),t==="accessor"){let{name:r}=s;return{set(l){let y=i.get.call(this);i.set.call(this,l),this.requestUpdate(r,y,e,!0,l)},init(l){if(l!==void 0)this._$changeProperty(r,void 0,e,l);return l}}}else if(t==="setter"){let{name:r}=s;return function(l){let y=this[r];i.call(this,l),this.requestUpdate(r,y,e,!0,l)}}throw Error(`Unsupported decorator location: ${t}`)};function p(e){return(i,s)=>typeof s==="object"?Ha(e,i,s):Ma(e,i,s)}var $a=!0,ka;if($a)globalThis.litIssuedWarnings??=new Set,ka=(e,i)=>{if(i+=e?` See https://lit.dev/msg/${e} for more information.`:"",!globalThis.litIssuedWarnings.has(i)&&!globalThis.litIssuedWarnings.has(e))console.warn(i),globalThis.litIssuedWarnings.add(i)};function I(e,i,s){return e?i(e):s?.(e)}var{_ChildPart:Zo}=Is,Ca=!0,Yo=Ca&&window.ShadyDOM?.inUse&&window.ShadyDOM?.noPatch===!0?window.ShadyDOM.wrap:(e)=>e;var js=(e)=>e.strings===void 0;var bt={ATTRIBUTE:1,CHILD:2,PROPERTY:3,BOOLEAN_ATTRIBUTE:4,EVENT:5,ELEMENT:6},yt=(e)=>(...i)=>({["_$litDirective$"]:e,values:i});class ft{constructor(e){}get _$isConnected(){return this._$parent._$isConnected}_$initialize(e,i,s){this.__part=e,this._$parent=i,this.__attributeIndex=s}_$resolve(e,i){return this.update(e,i)}update(e,i){return this.render(...i)}}var Ta=!0,jt=(e,i)=>{let s=e._$disconnectableChildren;if(s===void 0)return!1;for(let t of s)t._$notifyDirectiveConnectionChanged?.(i,!1),jt(t,i);return!0},Qt=(e)=>{let i,s;do{if((i=e._$parent)===void 0)break;s=i._$disconnectableChildren,s.delete(e),e=i}while(s?.size===0)},Ns=(e)=>{for(let i;i=e._$parent;e=i){let s=i._$disconnectableChildren;if(s===void 0)i._$disconnectableChildren=s=new Set;else if(s.has(e))break;s.add(e),Sa(i)}};function Ea(e){if(this._$disconnectableChildren!==void 0)Qt(this),this._$parent=e,Ns(this);else this._$parent=e}function Va(e,i=!1,s=0){let t=this._$committedValue,a=this._$disconnectableChildren;if(a===void 0||a.size===0)return;if(i){if(Array.isArray(t))for(let c=s;c<t.length;c++)jt(t[c],!1),Qt(t[c]);else if(t!=null)jt(t,!1),Qt(t)}else jt(this,e)}var Sa=(e)=>{if(e.type==bt.CHILD)e._$notifyConnectionChanged??=Va,e._$reparentDisconnectables??=Ea};class qi extends ft{constructor(){super(...arguments);this._$disconnectableChildren=void 0}_$initialize(e,i,s){super._$initialize(e,i,s),Ns(this),this.isConnected=e._$isConnected}["_$notifyDirectiveConnectionChanged"](e,i=!0){if(e!==this.isConnected)if(this.isConnected=e,e)this.reconnected?.();else this.disconnected?.();if(i)jt(this,e),Qt(this)}setValue(e){if(js(this.__part))this.__part._$setValue(e,this);else{if(Ta&&this.__attributeIndex===void 0)throw Error("Expected this.__attributeIndex to be a number");let i=[...this.__part._$committedValue];i[this.__attributeIndex]=e,this.__part._$setValue(i,this,0)}}disconnected(){}reconnected(){}}class Bs extends qi{host;element;prevData={};eventData={};render(e){return re}update(e,[i]){if(this.element!==e.element)this.element=e.element;this.host=e.options?.host??this.element,this.apply(i),this.groom(i),this.prevData={...i}}apply(e){if(!e)return;let{prevData:i,element:s}=this;for(let[t,a]of Object.entries(e)){if(a===i[t])continue;let c=t.slice(1);switch(t[0]){case"@":this.eventData[c]=a,this.applyEvent(c,a);break;case".":s[c]=a;break;case"?":if(a)s.setAttribute(c,"");else s.removeAttribute(c);break;default:if(a===null)s.removeAttribute(t);else s.setAttribute(t,String(a));break}}}groom(e){let{prevData:i,element:s}=this;if(!i)return;for(let[t,a]of Object.entries(i)){let c=t.slice(1);if(!e||!(t in e)&&s[c]===a)switch(t[0]){case"@":this.groomEvent(c,a);break;case".":s[c]=void 0;break;case"?":s.removeAttribute(c);break;default:s.removeAttribute(t);break}}}applyEvent(e,i){let{prevData:s,element:t}=this;if(this.eventData[e]=i,s[e])t.removeEventListener(e,this,i);t.addEventListener(e,this,i)}groomEvent(e,i){let{element:s}=this;Reflect.deleteProperty(this.eventData,e),s.removeEventListener(e,this,i)}handleEvent(e){let i=this.eventData[e.type];if(typeof i==="function")i.call(this.host,e);else i.handleEvent(e)}disconnected(){let{eventData:e,element:i}=this;for(let[s,t]of Object.entries(e)){let a=s.slice(1);i.removeEventListener(a,this,t)}}reconnected(){let{eventData:e,element:i}=this;for(let[s,t]of Object.entries(e)){let a=s.slice(1);i.addEventListener(a,this,t)}}}var E=yt(Bs);var Da=T`
	<path d="M5.688 3.5v.438H5.25v.438h-.438V1.313h-.438V.875h-.436V.438H3.5v6.125h2.625v-.438H5.25v-.438h.438v-.438h.438v-.438h.438V3.5z" fill="#b79cf8"/>
	<path d="M3.063.438v.438h-.438v.438h-.437v3.5h-.875v-.438H.438v1.75h.438v.438h2.625V.438z" fill="#ff7fc0"/>
	<path d="M3.938 0h-.875v.438h.875zm-.875.438h-.438v.438h.438z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875zm-.875.437h-.438v.438h.438zm0 1.75h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.188 5.25H1.75v.438h.438z" fill="#ffa5d3"/>
	<path d="M2.625 5.25h-.437v.438h.438zm-1.75.438H.438v.438h.438zm2.625.438H.875v.438H3.5z" fill="#ff1c90"/>
	<path d="M1.75 5.688h-.437v.438h.438zm-.438-.438H.875v.438h.438zm1.313-.875V3.5h-.437v1.313h.438v1.313h.438v-1.75zm.438-3.5v1.313h-.438v.438h.438v1.313h.438V.875z" fill="#ffa5d3"/>
	<path d="M6.125 3.5h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-3.5.875h-.874v.438h.875zm-.875-.438H.438v.438h.875z" fill="#f0f0f0"/>
	<path d="M.875 5.25v-.875H.438v.875z" fill="#f0f0f0"/>
	<path d="M4.813 1.313h-.438v.438h.438z" fill="#cdbafa"/>
	<path d="M2.625 1.313h-.437v1.313h.438z" fill="#f0f0f0"/>
	<path d="M4.375.438h-.437v.438h.438zm.438.438h-.438v.438h.438zM2.625 4.814h-.437v.438h.438zm3.938 0h-.438v.438h.438zm-.875.438v.438H5.25v.438h.875v-.875zm.438.875v.438H.875v.438h5.688v-.875zM.875 6.125H.438v.438h.438zM7 3.062H5.687V3.5H7zm-5.687.876H0v.438h1.313z" fill="#000"/>
	<path d="M.438 6.125V3.938H0v2.188zm6.563-1.313V3.5h-.438v1.313zM2.625.875h-.437v.438h.438zm-.875.438v3.063h-.437v.438h.875V1.313zm3.5 2.188V1.313h-.438v3.063h.438v-.438h.438V3.5z" fill="#000"/>
	<path d="M3.938.875H3.5v.875h.438zm.438 1.75V1.75h-.438V3.5h.438v.438h.438V2.625zm.875 1.75h-.438v.438h.438zm-1.313 0H3.5v1.313h.438zm.875 1.313h-.438v.438h.438zm0-.875h-.438v.438h.438zm.438.438h-.438v.438h.438z" fill="#cdbafa"/>
	<path d="M5.25 6.125v-.438h-.438v.438H3.5v.438h2.625v-.438zm.438-.875H5.25v.438h.438zm.438-.438h-.438v.438h.438z" fill="#816bee"/>
`;function ei(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Da}
	</svg>`}var Ia=T`
	<path d="M4.375 1.75v-.437h-.437V.438h-.875v.875h-.438v.438h-.437v.438h.438v.438h.438v.438h.875v-.44h.438v-.437h.438V1.75z" fill="#47baff"/>
	<path d="M4.375 5.25v.438h-.437v.875h-.875v-.875h-.438V5.25h-.437v-.438h.438v-.438h.438v-.436h.875v.438h.438v.438h.438v.438z" fill="#ff2c52"/>
	<path d="M3.063 0v.438h.875V0z" fill="#000"/>
	<path d="M3.063.438v.438h.875V.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.625v.438h.875v-.438z" fill="#4282d8"/>
	<path d="M3.063.438h-.438v.875h.438zM.438 3.063H0v.875h.438zm.875 0v-.438H.438v.438zm1.313-1.75h-.438v.438h.438z" fill="#000"/>
	<path d="M2.625 1.75h-.437v.438h.438zm.438-.438h-.438v.438h.438zm0 2.625v.438h.875v-.437z" fill="#f0f0f0"/>
	<path d="M3.063 6.125v.438h.875v-.438zm0-.875h-.438v.438h.438zm-.438-.438h-.437v.438h.438z" fill="#be0351"/>
	<path d="M3.063 4.375h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938 5.688h.438V5.25h-.438zm.438-.438h.438v-.438h-.438zm-.438-.438h.438v-.438h-.438z" fill="#be0351"/>
	<path d="M3.5 1.75h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.375 2.188h-.437v.438h.438zm.438-.438h-.438v.438h.438z" fill="#4282d8"/>
	<path d="M5.25 4.375h.438v-.437h.875v-.875h-.875v-.438H5.25v-.437h-.438v.438h-.438v.438h-.436v.875h.438v.438h.438v.438h.438z" fill="#C7C7C7"/>
	<path d="M6.563 3.063h-.438v.875h.438z" fill="#707070"/>
	<path d="M5.25 2.625v-.437h-.438v.438zm-.438.438v-.438h-.438v.438z" fill="#fff"/>
	<path d="M4.813 4.375v-.437h-.438v.438zm-.438-.438V3.5h-.437v.438zm1.313.438v-.437H5.25v.438zm-.438.438v-.438h-.438v.438z" fill="#707070"/>
	<path d="M1.75 4.375h-.437v-.437H.438v-.875h.875v-.438h.438v-.437h.438v.438h.438v.438h.438v.875h-.44v.438h-.437v.438H1.75z" fill="#C7C7C7"/>
	<path d="M.438 3.938h.438v-.875H.438z" fill="#fff"/>
	<path d="M2.625 3.938h.438v-.875h-.438z" fill="#707070"/>
	<path d="M2.188 2.625v-.437H1.75v.438zm-.438.438v-.438h-.437v.438zm.438.438v-.438H1.75v.438z" fill="#fff"/>
	<path d="M2.625 4.375v-.437h-.437v.438zm-.438.438v-.438H1.75v.438z" fill="#707070"/>
	<path d="M2.188 1.75H1.75v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.439v.438h.438zm.875.438h-.876v.875h.875zm.438.875h-.439v.438h.438zm.438.438h-.438v.438h.438zM1.75 2.188h-.437v.438h.438zm2.188 4.813v-.438h-.875v.438zm-.875-1.313h-.438v.875h.438zM.438 3.938v.438h.875v-.438zm2.188 1.313h-.438v.438h.438zm-.438-.438H1.75v.438h.438zm-.438-.438h-.437v.438h.438zm2.188-3.063h.438V.438h-.438zm2.625 2.625h.438v-.874h-.438zm0-.875v-.437h-.875v.438zM4.375 1.749h.438v-.436h-.438zm.438.438h.438V1.75h-.438zm-.438.438h.438v-.437h-.438zm-.437.438h.438v-.438h-.438zM2.625 4.376h.438v-.438h-.438zm-.438.438h.438v-.438h-.437z" fill="#000"/>
	<path d="M4.813 2.188h.438V1.75h-.438zm.438.438h.438v-.438h-.438zM3.938 6.564h.438v-.875h-.438zm1.75-2.625v.438h.875v-.439zm-1.313 1.75h.438v-.438h-.438zm.438-.438h.438v-.438h-.438zm.438-.438h.438v-.438h-.438z" fill="#000"/>
`;function ti(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ia}
	</svg>`}var Aa=T`
	<path d="M6.125 3.063v-.438h-.438v.438H4.374v-.438h-.436V1.313h.438V.875H3.063v1.75h-.438v.438H.438v.875h.438v.438h.438v-.438h1.313v.438h.438v1.313h-.44v.438h.438v.438h.875v-.438h.438v-.438h-.438V4.376h.438v-.438h1.313v.438h.438v-.438h.438v-.875z" fill="#ffb84b"/>
	<path d="M3.938 0h-.875v.438h.875zM2.625.875H1.313v.438h1.313zm-1.312.438H.875v1.313h.438zm1.75 0h-.438v1.313h.438zm1.313 0h-.438v1.313h.438zm1.75 0h-.438v1.313h.438zM5.688.875H4.375v.438h1.313zm-3.063 1.75H1.313v.438h1.313zm3.063 0H4.375v.438h1.313zM3.063.438h-.438v.438h.438z" fill="#000"/>
	<path d="M2.625 1.313h-.437v.438h.438zm-.437.437H1.75v.438h.438zm3.5-.438H5.25v.438h.438zm-.438.438h-.438v.438h.438zm.438 2.625H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-2.625-.438h-.437v.438h.438zm-.438.438H1.75v.438h.438z" fill="#57595f"/>
	<path d="M4.375.438h-.437v.438h.438zM.438 3.063H0v.875h.438z" fill="#000"/>
	<path d="M2.188 1.75v.438h-.875v.438h1.313V1.75zm3.063 0v.438h-.875v.438h1.313V1.75zM2.188 4.813v.438h-.875v.438h1.313v-.875zm3.063 0v.438h-.875v.438h1.313v-.875z" fill="#35363a"/>
	<path d="M.875 3.938H.438v.438h.438zm0-1.313H.438v.438h.438zM7 3.063h-.438v.875H7z" fill="#000"/>
	<path d="M6.563 3.063h-.438v.875h.438z" fill="#ba3500"/>
	<path d="M.875 3.063H.438v.875h.438z" fill="#f0f0f0"/>
	<path d="M6.563 2.625h-.438v.438h.438zm0 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M6.125 3.938h-.438v.438h.438zm-3.062 0h-.438v.438h.438zm-1.75 0H.875v.438h.438zm3.063 0h-.438v.438h.438z" fill="#ba3500"/>
	<path d="M3.938 6.563h-.875v.438h.875zm-1.313-.875H1.313v.438h1.313zM1.312 4.375H.875v1.313h.438zm1.75 0h-.437v1.313h.438zm1.313 0h-.437v1.313h.438zm1.75 0h-.438v1.313h.438zm-.438 1.313H4.374v.438h1.313zm-3.062-1.75H1.313v.438h1.313zm3.063 0H4.375v.438h1.313z" fill="#000"/>
	<path d="M2.625 3.5H1.313v.438h1.313zm3.063 0H4.375v.438h1.313z" fill="#ba3500"/>
	<path d="M3.063 6.125h-.438v.438h.438zm1.313 0h-.438v.438h.438z" fill="#000"/>
	<path d="M3.938 6.125h-.875v.438h.875z" fill="#ba3500"/>
	<path d="M3.938.438h-.875v.438h.875zm-.875.437h-.438v.438h.438V.438Z" fill="#f0f0f0"/>
	<path d="M4.375 5.688h-.437v.438h.438z" fill="#ba3500"/>
	<path d="M2.188 1.313h-.875v.875h.438V1.75h.438zm3.063 0h-.875v.875h.438V1.75h.438zM2.188 4.376h-.875v.875h.438v-.438h.438zm3.063 0h-.875v.875h.438v-.438h.438z" fill="#d8d8d8"/>
	<path d="M3.938 2.188V1.75H3.5V.875h-.437v1.313zm0 .438H3.5v.438h-.437v.438h-.438v.438h.438v.875h.438v1.313h.438v-1.75H3.5V3.5h.875v-.437h-.437zm2.188.438h-.438v.438h.438zm-3.063-.439h-.438v.438h.438zm-1.75.438H.875v.438h.438zm.875 0H1.75v.438h.438z" fill="#fd6214"/>
`;function ii(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Aa}
	</svg>`}var Pa=T`
	<path d="M5.688 2.625V1.75H5.25V.438h-.438v.438h-.438v.438h-.436v.438H3.5v.438H1.313v.438H.875v.875H.438v1.75h.438v.438h.438v.438h.438v.438h3.5v-.438h.438v-.438h.438V2.625z" fill="#fd6214"/>
	<path d="M0 3.5v1.75h.438V3.5zm6.563.438v1.313h.438V3.938zm-.438-1.313v1.313h.438V2.625zm-.438-.875v.875h.438V1.75z" fill="#000"/>
	<path d="M6.125 3.938v1.313h.438V3.938zm-.438-1.313v1.313h.438V2.625zm-.438-.875v.875h.438V1.75z" fill="#ba3500"/>
	<path d="M.438 2.625V3.5h.438v-.875zm2.625-1.313h-.438v.438h.438zm.875 0H3.5v.438h.438zM3.5 1.75h-.437v.438h.438zm-2.625.438v.438h.438v-.438zM.437 5.251v.438h.438v-.438zm.438.438v.438h.438v-.438zm.438.438v.438h.438v-.438zm4.813-.875v.438h.438v-.438zm-.438.438v.438h.438V5.69zm-.438.438v.438h.438v-.438zm-3.5.438v.438h3.5v-.438zM1.313 1.75v.438h.438V1.75zm.438-.438v.438h.438v-.437zm.438-.438v.438h.438V.875zm1.75 0v.438h.438V.875zm.438-.438v.438h.438V.438zm.438-.438v.438h.438V0z" fill="#000"/>
	<path d="M4.813.438v.438h.438V.438zm-.438.438v.438h.438V.875zm-.437.437v.438h.438v-.438zM3.5 1.75v.438h.438V1.75zm-1.312-.437v.438h.438v-.438zm-.438.437v.438h.438V1.75zm.875 0v.438h.438V1.75z" fill="#f0f0f0"/>
	<path d="M2.188 1.75v.438h.438V1.75z" fill="#fd6214"/>
	<path opacity=".5" d="M4.813 1.75v.438h.438V1.75zm.438 2.188V3.5h-.438v-.875h-.438v.438h-.437v.438H2.625v-.438h-.437v.875h-.875v.875h.438v.875h.438v.438h2.625v-.438h.438v-.875h.438v-.875z" fill="#fff"/>
	<path d="M1.313 2.188v.438h.438v-.438zm-.438.437V3.5h.438v-.875zm.875.875v.438h.438V3.5z" fill="#f0f0f0"/>
	<path d="M.875 5.25v.438h.438V5.25zm.438.438v.438h.438v-.438zm3.938 0v.438h.438v-.438zm.438-.438v.438h.438V5.25zm-3.938.875v.438h3.5v-.438z" fill="#ba3500"/>
	<path d="M.438 3.5v.875h.438V3.5zm4.375.875h-.438v-.437h-1.75v.438h-.437v.875h.438v.438h1.75v-.438h.438z" fill="#f0f0f0"/>
	<path d="M5.25.438v1.313h.438V.438z" fill="#000"/>
`;function si(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Pa}
	</svg>`}var Oa=T`
	<path d="M6.563.875h-.438V.438H4.812v1.313h-.438V.875h-.436V.438h-.875v.438h-.438v.875h-.437V.438H.875v.438H.438v1.75h.438v.438h.875v.438h.438v.875h.438v.438h.438v.438h.875v-.438h.438v-.438h.438V3.5h.438v-.437h.875v-.438h.438z" fill="#ff7fc0"/>
	<path d="M3.938 0h-.875v.438h.875zm-1.75 0H.875v.438h1.313zm3.938 0H4.813v.438h1.313zm.438.438h-.438v.438h.438zm.438.438h-.438v1.75h.438zM4.377.438h-.439v.438h.438v.875h.438V.438zm-2.189 0v1.313h.438V.875h.438V.438zm-1.313 0H.438v.438h.438zM.438.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm.875.438H.875v.438h.875zm4.375 0h-.875v.438h.875zm.438-.438h-.438v.438h.438zM5.251 3.938V3.5h-.438v.875h1.75v-.437zM1.75 3.5v.438H.438v.438h1.75V3.5zm-1.313.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm5.25.438H.875v.438h5.25zm.438-.438h-.438v.438h.438zm.438-1.75h-.438v1.75h.438zm-4.376 0h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-.875.875h-.876v.438h.875z" fill="#000"/>
	<path d="M4.813 4.375v.438h-.438v.438h-.437v.438h-.875v-.438h-.438v-.438h-.437v-.438H.438v1.75h.438v.438h5.25v-.438h.438v-1.75z" fill="#6be473"/>
	<path d="M1.75 5.25h-.437v.438h.438zm-.438-.438H.875v.438h.438zM5.25 6.125v-.438h-.438v.438h-.874v-.438h-.875v.438h-.875v-.438H1.75v.438H.875v.438h5.25v-.438zm.438-.875H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438.875h-.438v.438h.438z" fill="#008456"/>
	<path d="M2.625 3.938h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438-.875h-.438v.438h.438zm.875-.438h-.438v.438h.438zm.438-.875h-.438v.875h.438zM3.94 4.813h-.877v.438h.875z" fill="#ff1c90"/>
	<path d="M4.375 5.25h-.437v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-4.813.001v.875h.438v-.438h1.313v-.438zm.438-3.5H.438v.875h.438zM2.189.437H.875v.438h1.313zm.875.438h-.439v.438h.438zm.875-.438h-.876v.438h.875zm1.313 0h-.438v.875h.438V.875h.875V.438z" fill="#f0f0f0"/>
`;function ai(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Oa}
	</svg>`}var ja=T`
	<path d="M3.063.875v.438h.875V.875zm.875-.438v.438h1.75V.438zm1.75.438v.438h.438V.875zm.438.438v.438h.438v-.438zm.438.438v2.188h.438V1.75zm-.438 2.188v.875h.438v-.876zm-.438.875v.438h.438v-.438zm-.875.438v.438h.875v-.438zm-.875.438v.438h.875V5.69zm-.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M6.563 1.75h-.438v-.437h-.438V.875H3.938v.438h-.875V.875h-1.75v.438H.875v.438H.438v2.188h.438v.875h.438v.438h.875v.438h.875v.438h.875V5.69h.875v-.438h.875v-.438h.438v-.876h.438z" fill="#ff7fc0"/>
	<path d="M6.563 1.75h-.438v2.188h.438zm-.438 2.188h-.438v.875h.438zm-4.812 0H.875v.875h.438zm4.375.875h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875z" fill="#ff1b90"/>
	<path d="M1.313.438v.438h1.75V.438zM.875.875v.438h.438V.875zm-.437.438v.438h.438v-.438zM0 1.75v2.188h.438V1.75zm.438 2.188v.875h.438v-.875zm.438.875v.438h.438v-.438zm.438.438v.438h.875v-.438zm.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M1.313.875v.438h1.75V.875zm2.625 0v.438h1.75V.875zm-.875.438v.438h.875v-.438z" fill="#f0f0f0"/>
	<path opacity=".6" d="M4.813 2.625v-.437h-.875v.438h-.875v-.438h-.875v.438H1.75v1.313h.438v.438h.879v.438h.875v-.438h.871v-.439h.438V2.625z" fill="#fff"/>
	<path d="M5.688 1.313v.438h.438v-.438zm-4.813 0v.438h.438v-.438zm.438.438v.438h.438V1.75zM.438 1.75v.875h.438V1.75z" fill="#f0f0f0"/>
`;function ri(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ja}
	</svg>`}var Na=T`
	<path d="M6.125 2.625v.438H4.812v-.438h-.438v-.437h-.436V.875h.438V.438H.438v.438h.875v.438h.438v.438h.875v.875h-.438v.438H1.75v.875h-.437v.875H.875v.875H.438v.875h1.313v-.438h.875v-.438h.438v-.438h.438v-.438h.875v-.438h.438v-.437h.438v.438h.438v.438h.438v.438h.438V2.625z" fill="#ffe361"/>
	<path d="M6.125 0H4.812v.438h1.313zM1.75 6.563H.438v.438h1.313zm.875-.438H1.75v.438h.875zM1.313.875H.438v.438h.875zm.438.875v.438h.438v.438h.438V1.75zm0 1.313h-.438v.875h.438zm-.438.875H.875v.875h.438zm-.438.875H.438v.875h.438zm-.438.875H0v.875h.438zm3.938-.875H3.5v.438h.875zm0-4.813H.438v.438h3.938z" fill="#000"/>
	<path d="M4.375.438H.438v.438h3.938z" fill="#f0f0f0"/>
	<path d="M6.125 2.625H4.812v.438h1.313zM4.812.437h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813.875h-.438v.875h.438zM6.126.437H4.813v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.125 2.188H4.812v.438h1.313z" fill="#ba3500"/>
	<path d="M.438.438H0v.438h.438zm1.313.875h-.438v.438h.438zm.438 1.313H1.75v.438h.438zM6.564.438h-.438v.438h.438zm.438.438h-.438v1.313h.438z" fill="#000"/>
	<path d="M6.563.875h-.438v1.313h.438z" fill="#ba3500"/>
	<path d="M7 2.625h-.438V5.25H7z" fill="#000"/>
	<path d="M6.563 2.625h-.438V5.25h.438z" fill="#ffb84b"/>
	<path d="M6.563 2.188h-.438v.438h.438zM4.375.875h-.437v1.313h.438zm.438 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813 1.75h-.438v.438h.438z" fill="#ba3500"/>
	<path d="M3.063 5.688h-.438v.438h.438z" fill="#000"/>
	<path d="M4.375 3.063v.438h-.437v.438H3.5v.438h-.437v.438h-.438v.438h-.437v.438H1.75v.438h.875v-.438h.438v-.438h.438v-.438h.875v-.438h.438V3.063zM1.75 6.126h-.437v.438h.438z" fill="#ffb84b"/>
	<path d="M3.5 5.25h-.437v.438h.438z" fill="#000"/>
	<path d="M2.188 3.063H1.75v.438h.438zm.438-.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.188h-.438v.438h.438zm.438-.438h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M2.625 3.5h-.437v.438h.438zm-.875.438h-.437v.438h.438zm-.438.875H.875v.438h.438zm-.438.875H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.813 4.375h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438z" fill="#000"/>
	<path d="M6.125.875H4.812v1.313h1.313z" fill="#fd6214"/>
`;function oi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Na}
	</svg>`}var Ba=T`
	<path d="M6.563 0.876V0.437H3.937v0.437H1.313v2.187H0.437v2.187h5.25v-2.186h0.876z" fill="#bcef42"/>
	<path d="M4.813 5.687v-0.437H2.187v0.437z" fill="#7fb134"/>
	<path d="M6.563 0.876V0.437H3.937v0.437zm-2.626 0.437V0.876H2.187v0.437z" fill="#fff"/>
	<path d="M1.313 4.813v0.437h0.876v-0.437zm4.376 -0.437h-0.437v0.876h0.437zm0.876 -2.187h-0.437v0.876h0.437zm-0.437 0.876h-0.437v1.313h0.437z" fill="#7fb134"/>
	<path d="M7 0.437h-0.437v2.626H7z" fill="#000"/>
	<path d="M1.313 3.937H0.876v2.626h0.437z" fill="#4a8359"/>
	<path d="M6.563 0H3.937v0.437h2.626zM4.813 5.687H2.187v0.437h2.626zM3.937 0.437H2.187v0.437h1.75zM2.187 0.876h-0.874v0.437h0.876zm-0.874 0.437H0.876v0.876h0.437zM0.437 3.063H0v2.187h0.437v1.313h0.437V5.25H0.437zh0.437v-0.876H0.437zm5.25 2.187h-0.876v0.437h0.876zm0.437 -0.876h-0.437v0.876h0.437zh0.437V3.063h-0.437zM1.75 5.687h0.437v-0.437h-0.874v1.313h0.437zm-0.437 0.876H0.876V7h0.437z" fill="#000"/>
	<path d="M0.876 3.063h0.437v-0.876H0.876zm-0.438 0.874h0.437v-0.874H0.437zm1.75 -2.626h-0.874v0.876h0.437v-0.437h0.437z" fill="#fff"/>
	<path d="M1.75 3.5h0.876v-0.437h-0.876zm0.876 -0.437h0.876v-0.437h-0.876zm0.876 -0.437h0.876v-0.438H3.5zm0.876 -0.437h0.437v-0.438h-0.437zm0.437 -0.437h0.437v-0.438H4.814z" fill="#4a8359"/>
	<path d="M2.187 1.75v0.437h0.437v-0.437z" fill="#fff"/>
	<path d="M1.313 3.5v0.437h0.437V3.5z" fill="#4a8359"/>
`;function ni(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ba}
	</svg>`}var Ra=T`
	<path d="M2.188 2.625H1.75v.438H.875v.875H3.5v.875h-.437v.438h-.438v.438h-.437v.438H1.75v.438h.875v-.438h.438v-.438h.438v-.438h.438v-.438h.875v-.438h.438v-.437h.875v-.875H3.063v-.438h.438v-.437h.438V1.75h.438v-.437H3.5v.438h-.437v.438h-.875z" fill="#ffe361"/>
	<path d="M.438 3.063H0v.875h.438z" fill="#000"/>
	<path d="M.875 3.063H.438v.875h.438z" fill="#f0f0f0"/>
	<path d="M7 3.063h-.438v.875H7zm-5.687-.438H.438v.438h.875zm1.313-.875H1.75v.438h.875zm-.876.438h-.437v.438h.438z" fill="#000"/>
	<path d="M1.75 2.625h-.437v.438h.438zm.438-.438H1.75v.438h.438zm.438.438h-.438v.438h.438zm.438-.875h-.439v.438h.438zm.438-.438h-.439v.438h.438zm0 3.063h-.439v.438h.438zm-.438.438h-.439v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438H1.75v.438h.438zm-.438.438h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M5.25.875h-.438v.438h.438zm.438 3.063H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-.875.438h-.437v.438h.438zm-.438.438H3.5v.438h.438zm2.625-1.75h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M6.563 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.813 1.313h-.438v.438h.438zm-.438.438h-.437v.438h.438zm-.437.437H3.5v.438h.438zm-.438.437h-.437v.438h.438z" fill="#ffb84b"/>
	<path d="M4.375.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938.875h-.875v.438h.875zm-.875.438h-.438v.438h.438zM5.688 0H4.375v.438h1.313z" fill="#000"/>
	<path d="M5.688.438H4.375v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.563 2.625H3.5v.438h3.063zM4.375.437h-.437v.438h.438zm1.75 0h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.435v.438h.438zm2.188 1.75h-.875v.438h.875zm-1.313.875h-.875v.438h.875zm.438-.438h-.438v.438h.438zm-1.75 1.313h-.873v.438h.875zm.438-.438h-.436v.438h.438zm-1.75 1.313H1.313v.438h1.313zm.875-2.625H.438v.438h3.063zm-.438 2.188h-.436v.438h.438zm-1.75 0H.875v.438h.438zm.438-.438h-.436v.438h.438zm.438-.438H1.75v.438h.438zm.438-.438h-.437v.438h.438zm.438-.438h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813.875h-.438v.438h.438z" fill="#ffe361"/>
`;function hi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ra}
	</svg>`}var Ua=T`
	<path d="M6.125 1.75v-.437H5.25V.438H3.5v.438h-.437v.438h-.438V.875H1.313v.438H.875v1.75H.438v1.313h.438v-.438h.438V3.5h2.188v-.875h.438v-.437h2.188v.438h.438V1.75z" fill="#b79cf8"/>
	<path d="M3.938 2.625v.438H3.5v.875h.438v.875h.875v.438h1.313v-.438h.438V2.625z" fill="#9af4dc"/>
	<path d="M1.75 4.375v1.75h.438v.438h1.313v-.438h.438v-1.75z" fill="#9af4dc"/>
	<path d="M3.5 6.125H2.188v.438h1.313zm2.625-1.313H4.812v.438h1.313zm.438-.438h-.438v.438h.438zM3.938 5.687H3.5v.438h.438z" fill="#6c9ca6"/>
	<path d="M3.938 3.063H3.5v.438h.438zm.875.438h-.438v.438h.438zm1.313-.875H3.938v.438h2.188z" fill="#f0f0f0"/>
	<path d="M3.5.438h-.437v.438h.438zm3.063.875h-.438v.438h.438zm-.438 2.188h-.438v.875h.438zm-2.187-.876H3.5v.438h.438z" fill="#000"/>
	<path d="M3.938 2.188H3.5v.438h.438z" fill="#816bee"/>
	<path d="M1.313 3.938H.875v.438h.438zm1.75 1.75h-.438v.438h.438zm-.438-.438h-.437v.438h.438z" fill="#000"/>
	<path d="M2.625 5.25h-.437v.438h.438zm3.063-.875H5.25v.438h.438zm-.438-.438h-.438v.438h.438zM2.187 6.125H1.75v.438h.438zm1.75 0H3.5v.438h.438zM.874 4.375H.438v.438h.438zm.438 1.75H.875v.438h.438zm-.438.438H.438v.438h.438zM6.563 1.75v.875h-.438v.438h.438v1.75h.438V1.75zM5.688.875V.438H5.25v.875h.875V.875zM2.625.438H1.313v.438h1.313zm3.063 2.625H4.375v.438h1.313zM3.063 4.376H1.75v.438h1.313zm.438 2.188H2.188v.438h1.313zM3.063.875h-.438v.438h.438zm-1.75 0H.875v.438h.438z" fill="#000"/>
	<path d="M2.625.875H1.313v.438h1.313zm.438.438h-.438v.438h.438zm-1.313.875h-.437v.438h.438zm-.875.875H.438v.438h.438zm.438-1.75H.875v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.125 5.25H4.812v.438h1.313zm-1.75-.438V3.5h-.437v.438H3.5v.438h.438v1.75h.438v-.875h.438v-.438zm2.188 0h-.438v.438h.438zM.875 1.313H.438v1.75h.438zm-.437 1.75H0v1.313h.438zm1.313 1.75h-.438v1.313h.438zm1.75 0h-.438v.875h.438zm-3.063 0H0v1.75h.438zM5.25 0H3.5v.438h1.75z" fill="#000"/>
	<path d="M3.5.875h-.437v.438h.438zM5.25.437H3.5v.438h1.75z" fill="#f0f0f0"/>
	<path d="M6.125 2.188H3.938v.438h2.188z" fill="#000"/>
	<path d="M6.125 1.75v-.437h-.438v.438H3.938v.438h2.188v.438h.438V1.75z" fill="#816bee"/>
	<path d="M2.188 4.813H1.75v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.625v.438h-1.75v.438h2.188v-.876z" fill="#816bee"/>
	<path d="M3.063 3.063v.438h-1.75v.438h2.188v-.876z" fill="#000"/>
	<path d="M1.313 3.5H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#816bee"/>
	<path d="M1.313 3.938v.438H.875v.438H.438v1.75h.438v-.438h.438V4.813h.438v-.438h1.75v-.437z" fill="#9af4dc"/>
	<path d="M1.313 4.375H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.313 5.688H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#6c9ca6"/>
	<path d="M3.5 3.938H1.313v.438h2.188z" fill="#f0f0f0"/>
`;function li(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ua}
	</svg>`}var La=T`
	<path d="M6.125 2.188v-.875h-.438V.875h-.438V.438h-.875v.438h.438v.438h.438v1.75h-.438v.438h-.438v.438H2.625V3.5h-.437v-.437H1.75v-1.75h.438V.875h.438V.438H1.75v.438h-.437v.438H.875v.875H.438v2.625h.438v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h.438V2.188z" fill="#b79cf8"/>
	<path d="M2.625 0H1.75v.438h.875zM.875 1.313H.438v.875h.438zm1.313 0H1.75v1.75h.438zm2.188 2.188H2.625v.438h1.75z" fill="#000"/>
	<path d="M4.375 3.938h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M.438 2.188H0v2.625h.438zm4.375 4.375H2.188v.438h2.625z" fill="#000"/>
	<path d="M.875 4.375H.438v.438h.438zm4.813.875h-.875v.438H2.188V5.25h-.875v-.438H.875v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h-.438zm.875-.875h-.438v.438h.438z" fill="#816bee"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438z" fill="#000"/>
	<path d="M2.625.438H1.75v.438h.875zM1.75.875h-.437v.438h.438zm-.437.438H.875v.438h.438zm-.438.875H.438v.438h.438zm.438.438H.875v.438h.438zm.875.438H1.75v.438h.438zm.438.438h-.438v.438h.438zm2.625-.438h-.438v.438h.438zM4.813.439h-.438v.438h.438zm0 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063.438h-.438v.438h.438zm-.438.437h-.437v.438h.438zm0 2.188h-.437v.438h.438zm-1.75 1.75H.438v.875h.438zm.438.875H.875v.438h.438zM5.251 0h-.875v.438h.875zm.438 6.125h-.875v.438h.875zm-3.5 0h-.876v.438h.875zm4.374-4.812h-.438v.875h.438zm-1.313 0h-.438v1.75h.438zM7 2.188h-.438v2.625H7zM5.687.438h-.438v.438h.438zm.438.438h-.438v.438h.438zM4.375.438h-.437v.438h.438zm.438.438h-.438v.438h.438zm0 2.188h-.438v.438h.438zm1.75 1.75h-.438v.875h.438zm-.438.875h-.438v.438h.438z" fill="#000"/>
	<path d="M2.188.875H1.75v.438h.438z" fill="#b79cf8"/>
`;function ci(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${La}
	</svg>`}var Fa=T`
	<path d="M4.813 5.25v-.875h-.438v-.437h-1.75v.438h-.437v.875H1.75v1.313h3.5V5.251z" fill="#ffe361"/>
	<path d="M6.125 1.313V.875H5.25V.438h-3.5v.438H.875v.438H.438v2.625h.438v.438h.875v-.439h3.5v.438h.875v-.438h.438V1.313z" fill="#ff2c52"/>
	<path d="M5.25 0h-3.5v.438h3.5z" fill="#000"/>
	<path d="M5.25.438h-3.5v.438h3.5zm-3.5.437H.875v.438h.875zm4.375 0H5.25v.438h.875z" fill="#fff"/>
	<path d="M5.25 6.563h-3.5v.438h3.5zM.438 1.313H0v2.625h.438zM1.751.438H.875v.438h.875z" fill="#000"/>
	<path d="M.875 3.063v-1.75H.438v2.625h.875v-.875z" fill="#fff"/>
	<path d="M6.563 1.313h-.438v2.625h.438z" fill="#be0351"/>
	<path d="M6.563 2.625h-.875V3.5h.875zM5.25.875h-.875v.875h.875z" fill="#fff"/>
	<path opacity=".5" d="M6.563 2.625h-.438V3.5h.438z" fill="#be0351"/>
	<path d="M4.375 3.063h-1.75v.438h1.75zm.875.438h-.875v.438h.875zM2.625 3.5H1.75v.438h.875z" fill="#be0351"/>
	<path d="M2.625 4.375h-.437v.875h.438z" fill="#fff"/>
	<path d="M4.813 4.375h-.438v.875h.438zm0 .875v.875H1.75v.438h3.5V5.25z" fill="#ffb84b"/>
	<path d="M2.188 5.25H1.75v.875h.438z" fill="#fff"/>
	<path d="M1.75 3.938H.875v.438h.875zm4.375 0H5.25v.438h.875z" fill="#be0351"/>
	<path d="M3.5 2.625h-.875V3.5H3.5z" fill="#fff"/>
	<path opacity=".5" d="M3.5 3.063h-.875v.438H3.5z" fill="#be0351"/>
	<path d="M4.375 3.5h-1.75v.438h1.75z" fill="#000"/>
	<path d="M4.375 3.938h-1.75v.438h1.75z" fill="#fff"/>
	<path d="M.875.875H.438v.438h.438z" fill="#000"/>
	<path d="M2.188 1.313H1.75v.438h.438z" fill="#fff"/>
	<path d="M1.75 5.25h-.437v1.313h.438zm.438-.875h.438v-.437H1.75v.438H.875v.438h.875v.438h.438zM.875 3.938H.438v.438h.438zM7 1.313h-.438v2.625H7zM6.125.438H5.25v.438h.875zm.438.438h-.438v.438h.438zm-.438 3.5H5.25v-.438h-.875v.438h.438v.875h.438v1.313h.438V5.251h-.438v-.438h.875zh.438v-.438h-.438z" fill="#000"/>
`;function di(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Fa}
	</svg>`}var Wa=T`
	<path d="M6.125 3.063v-.438H5.25v-.437h-.438V1.75h-.438V.875h-.436V.438h-.875v.438h-.438v.875h-.437v.438H1.75v.438H.875v.438H.438v.875h.438v.438h.875v.438h.438v.438h.438v.875h.438v.438h.875v-.438h.438v-.875h.438v-.438h.438v-.438h.875v-.44h.438v-.875z" fill="#47baff"/>
	<path d="M4.813 3.063h-.875v-.438h-.875v.438h-.875v.875h.875v.438h.875v-.438h.875z" fill="#b5e3ff"/>
	<path d="M1.313 0H.438v.438h.875zm.875.438h-.875v.438h.875zm-.438 1.75H.875v.438h.875zM.438.438H0v.875h.438z" fill="#000"/>
	<path d="M1.313.438H.438v.875h.438V.875h.438z" fill="#f0f0f0"/>
	<path d="M.438 3.063H0v.875h.438zM7.001.438h-.438v.875h.438zm-.438.875h-.438v.875h.438zm-5.688 0H.438v.875h.438zm1.75-.438h-.437v.875h.438zm2.188 0h-.438v.875h.438zM3.063.438h-.438v.438h.438z" fill="#000"/>
	<path d="M3.063.875h-.438v.438h.438zm.438.438h-.438v.438h.438zm-1.313.875H1.75v.438h.438zm-.875.437H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.313 6.563v-.438h.875V5.25H1.75v-.438H.875v.875H.438v.875z" fill="#b79cf8"/>
	<path d="M.875 5.688H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.188 1.75H1.75v.438h.438z" fill="#000"/>
	<path d="M2.188.875H.875v1.313h.875V1.75h.438zm3.938 1.313V.875H4.813v.875h.438v.438z" fill="#b79cf8"/>
	<path d="M2.188.875H1.75v.875h.438zm-.438.875h-.437v.438h.438zm4.375-.438h-.438v.875h.438zm.438-.438h-.438v.438h.438z" fill="#816bee"/>
	<path d="M5.688 6.563v-.438h-.875V5.25h.438v-.438h.875v.875h.438v.875z" fill="#b79cf8"/>
	<path d="M6.563 5.688h-.438v.438h.438zm-.438-.875h-.438v.438h.438z" fill="#816bee"/>
	<path d="M.875 2.625H.438v.438h.438zM7 3.063h-.438v.875H7zm-.438-.438h-.438v.438h.438zM4.374.437h-.436v.438h.438zm.875 1.313h-.438v.438h.438zM3.938 0h-.875v.438h.875z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875zm0 2.625h-.875v.875h.875zM6.563.438h-.875v.438h.875zm-.875.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 2.188h-.875v.438h.875zm0 2.188h-.875v.438h.875zM6.563.001h-.875v.438h.875zm-.875.438h-.875v.438h.875zm.438 1.75h-.875v.438h.875zM1.313 6.563H.438v.438h.875zm.875-.438h-.875v.438h.875zm-.438-1.75H.875v.438h.875zM.437 5.688H0v.875h.438zm6.563 0h-.438v.875H7zm-.438-.875h-.438v.875h.438zm-5.687 0H.438v.875h.438zm1.75.438h-.437v.875h.438zm2.188 0h-.438v.875h.438zm-1.75.875h-.438v.438h.438zm-.875-1.313H1.75v.438h.438z" fill="#000"/>
	<path d="M2.188 5.25H1.75v.875h.438zm-.438-.438h-.437v.438h.438z" fill="#816bee"/>
	<path d="M.875 3.938H.438v.438h.438zm1.313-.875H1.75v.875h.438zm.875-.438h-.875v.438h.875zm0 1.313h-.875v.438h.875zm2.188-.875h-.438v.875h.438zm-.438-.438h-.875v.438h.875zm0 1.313h-.875v.438h.875zm1.75 0h-.438v.438h.438z" fill="#000"/>
	<path d="M6.563 3.063h-.438v.875h.438zm-.438-.438h-.438v.438h.438zm0 1.313h-.438v.438h.438zm-.875 0h-.438v.438h.438zm-1.313.875h-.874v.438h.875zm.438-.438h-.437v.438h.438zm-1.313 0h-.437v.438h.438zm.875 1.75h-.874v.438h.875zm.438-.438h-.437v.438h.438zm-1.313 0h-.437v.438h.438zm-.874-1.749H1.75v.438h.438zM.875 3.5H.438v.438h.438zm.438.438H.875v.438h.438z" fill="#4282d8"/>
	<path d="M4.375 6.125h-.437v.438h.438zm.875-1.313h-.438v.438h.438zm-1.313 1.75h-.874V7h.875zm2.625 0h-.875V7h.875zm-.875-.438h-.875v.438h.875zm.438-1.75H5.25v.438h.875z" fill="#000"/>
`;function mi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Wa}
	</svg>`}var qa=T`
	<path d="M3.938.438h-.875v1.75h.875zm.875 2.625v-.438h-.438v-.437h-1.75v.438h-.437v.438H.438v.875h1.75v.438h.438v.438h.438v1.75h.875v-1.75h.438v-.438h.438v-.439h1.75v-.875z" fill="#bcef42"/>
	<path d="M1.75 0h-.437v.438h.438zm.875 2.188h-.437v.438h.438zm2.188 0h-.438v.438h.438zM5.688 0H5.25v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zM3.938 0h-.875v.438h.875z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 1.313h-.875v.438h.875zm0 .438h-.875v.438h.875z" fill="#7fb134"/>
	<path d="M3.938 5.25h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 6.125h-.875v.438h.875zm0-1.313h-.875v.438h.875z" fill="#7fb134"/>
	<path d="M3.938 2.625h-.875v.438h.875zm0 1.313h-.875v.438h.875zm.438-.875h-.438v.875h.438z" fill="#000"/>
	<path d="M5.25 3.063h-.438v.875h.438z" fill="#7fb134"/>
	<path d="M3.063 3.063h-.438v.875h.438z" fill="#000"/>
	<path d="M2.625 2.625h-.437V3.5h.438z" fill="#f0f0f0"/>
	<path d="M1.313.438H.875v.438h.438z" fill="#000"/>
	<path d="M1.313.438v.438H.875v.438H.438v.438h1.313V.438z" fill="#6be473"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.75 1.313H.438v.438h1.313z" fill="#008456"/>
	<path d="M5.25 5.25v1.313h.438v-.438h.438v-.438h.438v-.438zm-4.812 0v.438h.438v.438h.438v.438h.438V5.251z" fill="#6be473"/>
	<path d="M1.75 5.25H.438v.438h1.313z" fill="#f0f0f0"/>
	<path d="M1.313 5.688v.875h.438v-.875z" fill="#008456"/>
	<path d="M6.125 1.313V.875h-.438V.438h-.438v1.313h1.313v-.438z" fill="#6be473"/>
	<path d="M5.688.438H5.25v.438h.438zm0 2.625H5.25v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.563 3.5H5.25v.438h1.313z" fill="#7fb134"/>
	<path d="M6.563 1.313H5.25v.438h1.313z" fill="#008456"/>
	<path d="M.875.875H.438v.438h.438zM3.063.437h-.438v1.75h.438zm1.313 0h-.438v1.75h.438zm2.625 2.625h-.438v.875h.438zm-.438-.438h-1.75v.438h1.75zm0 1.313h-1.75v.438h1.75zM.438 3.063H0v.875h.438zm1.75-.438H.438v.438h1.75z" fill="#000"/>
	<path d="M1.75 3.063H.438v.875h.438V3.5h.875z" fill="#f0f0f0"/>
	<path d="M2.188 3.938H.438v.438h1.75zM.438 1.313H0v.438h.438zm1.313 5.25h-.438v.438h.438zm.875-2.188h-.438v.438h.438z" fill="#000"/>
	<path d="M1.75 3.5h-.437v.438h.438zm.438-.438H1.75v.875h.438z" fill="#7fb134"/>
	<path d="M2.188 3.063H1.75v.875h.438z" fill="#3f581a"/>
	<path d="M4.375 4.375h-1.75v.438h1.75z" fill="#7fb134"/>
	<path d="M4.375 2.188h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M4.813 4.375h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813 3.938h-.438v.438h.438z" fill="#7fb134"/>
	<path d="M5.688 6.563H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zM3.939 6.562h-.876V7h.875zm-2.625-.438H.875v.438h.438zm-.438-.438H.438v.438h.438zm2.188-.875h-.439v1.75h.438zm1.313 0h-.439v1.75h.438zM1.75 1.75H.438v.438h1.75V.438H1.75zm3.5 0V.438h-.438v1.75h1.75V1.75z" fill="#000"/>
	<path d="M.438 4.813v.438h1.313v1.313h.438v-1.75zm4.375 0v1.75h.438V5.25h1.313v-.438zM.438 5.25H0v.438h.438z" fill="#000"/>
	<path d="M5.688 6.125H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438z" fill="#008456"/>
	<path d="M5.688 5.25H5.25v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938 3.063h-.875v.875h.875z" fill="#7fb134"/>
	<path d="M3.938 1.75h-.875v.438h.875zm0 3.063h-.875v.438h.875zm1.313-1.75h-.438v.875h.438z" fill="#3f581a"/>
`;function fi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${qa}
	</svg>`}var Za=T`
	<path d="M4.813 4.375h.438v-.437h1.313V3.5H5.251v-.437h-.438V1.75h.875v-.437H4.375v.438H3.063v-.438h-.438V.875H1.75v.438h-.437v.438H.875v.438H.438v2.625h.438v.438h.438v.438h.438v-.875h1.75v.438h-.439v.438h.438v.438h.875v-.438h1.313v-.438h-.875z" fill="#54cfff"/>
	<path d="M3.938 4.813H3.5v.438h.438zm1.75.438H5.25v.438h.438zm.875-1.75h-.438v.438h.438zM5.25 3.063h-.438v.438h.438zM1.312 4.376H.875v.438h.438zm.438.438h-.437v.875h.438zm2.625.875H3.063v.438h1.313zm0-1.313h-.437v.438h.438z" fill="#4282D8"/>
	<path d="M3.938 0H3.5v.438h.438zm.438.438h-.438v.438h.438zm-.876 0H1.75v.438H3.5zM1.75.875h-.437v.438h.438zm1.313 0h-.438v.438h.438zm.438.438h-.438v.438h.438zm.875 0h-.438v.438h.438zM5.689.875H4.376v.438h1.313zm.438.438h-.438v.438h.438zm-4.814 0H.875v.438h.438zm-.438.437H.438v.438h.438zm-.437.438H0v2.625h.438zm.875.438H.875v1.75h.438zm.438-.438h-.438v.438h.438zm2.188-.438H1.75v.438h2.188z" fill="#000"/>
	<path d="M3.938 1.75H3.5v.875h.438zm1.75 0h-.875v.438h.875z" fill="#000"/>
	<path d="M5.25 1.75h-.438v1.313h.438zm1.313 1.313H5.25v.438h1.313zm.438.438h-.438v.438h.438zm-2.625-.875h-.438v1.75h.438zm2.188 1.313H5.251v.438h1.313zm-1.313.438h-.438v.875h.438z" fill="#000"/>
	<path d="M5.688 4.813h-.875v.438h.875zm.438.438h-.438v.438h.438zm-.438.438H4.375v.438h1.313zm-1.313.438h-1.75v.438h1.75zM3.5 4.814H1.75v.438H3.5zm-.875 1.75h-.437v.438h.438zm-.438-.438H1.75v.438h.438zm-.438-.438h-.436v.438h.438zm.438-.438H1.75v.438h.438zm.875 0h-.437v.438h.438zm-1.75 0H.875v.438h.438zm-.438-.438H.438v.438h.438zm.875-.438h-.436v.438h.438zm2.188 0H3.5v.438h.438z" fill="#000"/>
	<path d="M3.938 2.625H3.5v-.437H1.75v.438h-.437v1.75h.438v.438h1.75v-.438h.438z" fill="#9af4dc"/>
	<path d="M3.5 4.375H1.75v.438H3.5zm-1.75-.437h-.437v.438h.438zm2.188 0H3.5v.438h.438z" fill="#6c9ca6"/>
	<path d="M1.75 2.625h-.437v.438h.438zm.875.438h-.437v.438h.438zm.875-.875H1.75v.438H3.5z" fill="#f0f0f0"/>
	<path d="M3.5 5.688h-.437v.438h.438z" fill="#000"/>
	<path d="M.875 2.188H.438v.875h.438zm.875-.875h-.437v.438h.438zm.875-.438H1.75v.438h.875zm3.063.438H4.375v.438h1.313zM3.938.438H3.5v.438h-.437v.438h.438v.438h.438v-.439h.438V.875h-.439zM2.625 5.25h-.437v.438H1.75v.438h.438v.438h.438v-.438h.438v-.438h-.439z" fill="#f0f0f0"/>
`;function pi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Za}
	</svg>`}var Ya=T`
	<path d="M5.688 1.313V.875h-.875v.438h-.438V.875h-.437V.438h-.875v.438h-.438v.438h-.437V.875h-.875v.438H.875v1.75h.875v.438h.438v-.438h2.625v.438h.438v-.438h.875v-1.75z" fill="#d1cdd5"/>
	<path d="M6.125 3.938V3.5h-1.75v-.437h-1.75v.438H.875v.438H.438v1.313h.438v.438h1.75v.438h.438v.438h.875v-.438h.438V5.69h1.75v-.438h.438V3.938z" fill="#57595f"/>
	<path d="M3.938 0h-.875v.438h.875zm-.875.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438zm-1.313 0h-.438v.438h.438zM2.625.875h-.437v.438h.438zM2.188.438h-.875v.438h.875zm-1.313.875H.438v1.75h.438zm.438-.438H.875v.438h.438zM.875 3.5H.438v.438h.438zm-.437.438H0v1.313h.438zm.438 1.313H.438v.438h.438zm1.75.438H.875v.438h1.75zm.438.438h-.439v.438h.438zm.875.438h-.876v.438h.875zm.438-.438h-.439v.438h.438zm1.75-.438h-1.75v.438h1.75zm.438-.438h-.438v.438h.438zm.438-1.313h-.438v1.313h.438zM6.565 3.5h-.438v.438h.438zm0-2.188h-.438v1.75h.438zM2.188 3.5H1.75v.438h.438zm.438-.438h-.438V3.5h.438zm1.75-.438H2.625v.438h1.75zm.438.438h-.438V3.5h.438zm.438.438h-.438v.438h.438zm.438-.438h-.438V3.5h.875v-.437zm-4.377.001H.875v.438h.875v-.438z" fill="#000"/>
	<path d="M.875 4.813H.438v.438h.438zm.438.438H.875v.438h.438zm1.75.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm-.438.438h-.875v.438h.875zm2.188-.875h-.438v.438h.438zm.438-1.313h-.438v1.313h.438z" fill="#35363a"/>
	<path d="M1.313 2.625H.875v.438h.438zm.875.438H1.75v.438h.438zm3.063 0h-.438v.438h.438zm-2.626-.438h-.437v.438h.438zm2.188 0h-.438v.438h.438z" fill="#847d8b"/>
	<path d="M5.25 3.063h-.438v.438h.438zm-.875-.875h-1.75v.438h1.75zm1.75-.438h-.438v1.313h.438z" fill="#847d8b"/>
	<path d="M1.75 1.75h-.437v.438h.438zm-.437-.437H.875v.438h.438zm.875-.438h-.875v.438h.875zm.875 0h-.438v.438h.438zm.875-.438h-.875v.438h.875zm.438.438h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M.875 3.938H.438v.438h.438zm.438-.438H.875v.438h.438zm1.313 0h-.438v.438h.438zm1.75-.438H2.625V3.5h1.75zm.875.875h-.438v.438h.438zm.875-.438h-.875v.438h.875z" fill="#d8d8d8"/>
`;function vi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ya}
	</svg>`}var Ka=T`
	<path d="M6.125 1.75v-.437h-.438V.875h-.438V.438H2.625v.438H1.75v.438h-.437v.438H.875v.875H.438v2.188h.438v.438h.438v.438h.438v.438h.438v.438h2.188v-.438h.875v-.438h.438v-.438h.438v-.875h.438V1.75z" fill="#bcef42"/>
	<path d="M6.563.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M1.313 5.688H.438v.438h.875z" fill="#bcef42"/>
	<path d="M1.75 6.125H.438v.438h1.313z" fill="#7fb134"/>
	<path d="M6.563 3.5h-.438v.875h.438z" fill="#816bee"/>
	<path d="M5.25.438H2.625v.438H5.25z" fill="#f0f0f0"/>
	<path d="M5.25.875H2.625v.438H5.25z" fill="#b79cf8"/>
	<path d="M4.375 6.125H2.188v.438h2.188z" fill="#816bee"/>
	<path d="M6.563.875h-.438v.438h.438z" fill="#bcef42"/>
	<path d="M2.625 2.188h-.437v.438h.438zM1.313 1.75H.875v.438h.438zm.438-.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.625 1.313h-.437v.438h.438zm3.063 0H5.25v.438h.438z" fill="#b79cf8"/>
	<path d="M2.188.875H1.75v.438h.438zm.875 1.75h-.438v.438h.438zM.875 5.25H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.125 4.813h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438z" fill="#816bee"/>
	<path d="M6.563.438v.875h-.438V.875h-.438v.438h.438v.438h.438v2.625h.438V.438zm-5.25.875H.875v.438h.438zm.438-.438h.875V.438H1.75zh-.438v.438h.438zm4.813 3.5h-.438v.875h.438zM.875 1.75H.438v.875h.438zM5.25 6.125h-.875v.438h.875zm.875-.875h-.438v.438h.438zm-4.812 0H.875v.438h.438zm.438.438h-.438v.438h.438zm-.875-.875H.438v.438h.438zm4.813.875h-.438v.438h.438zM.438 2.625H0v3.938h.438z" fill="#000"/>
	<path d="M5.25.875h.438V.438h.875V0H2.625v.438H5.25zM2.188 6.563v-.438H1.75v.438H.438v.438h3.938v-.438z" fill="#000"/>
	<path d="M.875 2.625H.438V3.5h.438z" fill="#f0f0f0"/>
	<path d="M4.375 2.625H3.5v.438h.875zm-.438 1.75h-.874v.438h.875zm.875-1.313h-.438v.875h.438zm-3.5 1.75h.875v-.438H1.75V2.188h-.437zm3.5-3.063H3.063v.438h1.75zm-.438 3.5H2.625v.438h1.75zm2.188-3.063h-.438v1.313h.438zM.875 3.5H.438v1.313h.438zm1.313-1.75H1.75v.438h.438zm1.313 1.313h-.438v.438h.438zm-.438.875h-.438v.438h.438zm-.438.875h-.437v.438h.438zm1.75-.875h-.437v.438h.438zm.438.875h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-2.188-1.75v-.437h-.438v.438h-.437v1.313h.438V2.625zm3.063-.875h-.438v.438h.438zm-.875.438h-.438v.438h.438zm.438.438h-.438v1.75h.438zM1.313 4.813H.875v.438h.438zm.438.438h-.438v.438h.438zm.438.438H1.75v.438h.438z" fill="#b79cf8"/>
`;function ui(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ka}
	</svg>`}var Xa=T`
	<path d="M6.125 1.75v-.437h-.438V.875h-.438V.438H1.75v.438h-.437v.438H.875v.438H.438v2.625h.438v.438h.438v.438h.438v.875h.438v.438h2.625v-.438h.438v-.875h.438v-.438h.438v-.438h.438V1.75z" fill="#d1cdd5"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438zm-.438.438H.438v.438h.438zm.875 3.938h-.437v.875h.438zm-.438-.438H.875v.438h.438zm.875 1.313H1.75v.438h.438zM.874 4.376H.438v.438h.438z" fill="#000"/>
	<path d="M1.75 4.813h-.437v.438h.438zm.438.875H1.75v.438h.438zm-.875-1.313H.875v.438h.438zm1.75-1.313H1.75v1.313h1.313z" fill="#847d8b"/>
	<path d="M3.063 3.5h-.875v.875h.875z" fill="#57595f"/>
	<path d="M5.25 3.063H3.938v1.313h1.313z" fill="#847d8b"/>
	<path d="M5.25 3.5h-.875v.875h.875z" fill="#57595f"/>
	<path d="M5.25 5.254h.438v-.438H5.25zm-.438.875h.438v-.438h-.438zm.875-1.313h.438v-.438h-.438z" fill="#847d8b"/>
	<path d="M.438 1.75H0v2.625h.438z" fill="#000"/>
	<path d="M.875 1.75H.438v2.625h.438z" fill="#fff"/>
	<path d="M5.25.879h.438V.441H5.25zm.438.438h.438V.879h-.438zm.438.438h.438v-.438h-.438zM5.251 6.13h.438v-.875h-.438zm.438-.875h.438v-.438h-.438zm-.875 1.313h.438V6.13h-.438zm1.313-1.75h.438V4.38h-.438zm.438-.438h.438V1.755h-.438z" fill="#000"/>
	<path d="M6.125 4.379h.438V1.754h-.438z" fill="#847d8b"/>
	<path d="M1.75 0v.438h3.5V0z" fill="#000"/>
	<path d="M1.75.875h-.437v.438h.438zm-.437.438H.875v.438h.438zm.438.438h-.438v.438h.438zm3.5-.433h.438V.88h-.438zm.438.438h.438v-.438h-.438zM1.75.438v.438h3.5V.438z" fill="#fff"/>
	<path d="M2.188 6.563v.438h2.625v-.438z" fill="#000"/>
	<path d="M2.188 6.125v.438h2.625v-.438z" fill="#847d8b"/>
	<path d="M3.063 5.688h-.438v.875h.438zm1.313 0h-.438v.875h.438z" fill="#57595f"/>
`;function gi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Xa}
	</svg>`}var Ga=T`
	<path d="M3.063 0H1.75v.438h1.313zm1.75.438h-1.75v.438h1.75zm-.875 2.187H3.5v1.75h.438zm-3.5-.437H0v2.625h.438zM6.563.875h-1.75v.438h1.75z" fill="#000"/>
	<path d="M3.063.438H1.75v.438h1.313zm1.75.438h-1.75v.438h1.75zm1.75.438h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M3.063 6.563H1.75v.438h1.313z" fill="#000"/>
	<path d="M2.625 6.125v-.438h-.437v-.875H1.75V2.188h.438v-.875h.438V.875H1.75v.438H.875v1.75H.438v1.75h.438v.875h.438v.438h.438v.438h1.313v-.438z" fill="#ffe361"/>
	<path d="M3.063 6.125H1.75v.438h1.313z" fill="#ffb84b"/>
	<path d="M4.813 6.125h-1.75v.438h1.75z" fill="#000"/>
	<path d="M4.375 5.688V5.25h-.437v-.875H3.5v-1.75h.438V1.75h.438v-.437H3.063v.438h-.438v1.313h-.437v1.75h.438v.875h.438v.438h1.75v-.438z" fill="#ffe361"/>
	<path d="M6.563 5.688h-1.75v.438h1.75zM1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438zm-.438.438H.438v.875h.438zm6.125 0h-.438v.438H7zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.875h.438zm.875 3.063h-.438v.438h.438zm-.438-.438h-.438v.438h.438zm-.438-.875h-.438v.875h.438zm-.438-.875h-.438v.875h.438zM1.747 6.127h-.434v.438h.438zm-.438-.438H.875v.438h.438zm-.438-.875H.438v.875h.438zm1.313-2.625H1.75v2.625h.438zM3.059.876h-.434v.438h.438zm-.434.437h-.437v.875h.438z" fill="#000"/>
	<path d="M.875 2.188H.438v.875h.438zm1.75 0h-.437v.875h.438z" fill="#f0f0f0"/>
	<path d="M2.188 1.313H1.75v.875h.438z" fill="#ffb84b"/>
	<path d="M4.813 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M1.75.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.625.875h-.437v.438h.438zm1.313.875H3.5v.875h.438zm.438-.438h-.438v.438h.438zm-2.188 3.5H1.75v.438h.438zm-.438.875h-.437v.438h.438zm-.438-.875H.875v.875h.438zm2.188.875v-.438h-.437v-.438h-.438v.875h.438v.438h1.75v-.438zm.438-1.313H3.5v.438h.438z" fill="#ffb84b"/>
	<path d="M4.375 5.688V5.25h-.437v-.875H3.5v-1.75h.438V1.75h.438v-.437H3.063v.438h-.438v1.313h-.437v1.75h.438v.875h.438v.438h1.75v-.438z" fill="url(#a)"/>
	<path d="M6.125 5.25v-.438h-.438v-.874h-.438v-.875h.438v-.875h.438V1.75H4.812v.438h-.438v.438h-.436v1.75h.438v.875h.438v.438h1.75v-.438z" fill="#ff2c52"/>
	<path d="M5.688 2.188H5.25v.875h.438zm.438-.438h-.438v.438h.438zm-.438 2.188H5.25v.438h.438zM5.25 5.251v-.438h-.875v.438h.438v.438h1.75v-.438z" fill="#be0351"/>
	<path d="M1.313 1.313H.875v.438h.438zm0 1.75H.875v.438h.438zm1.75-1.75h-.438v.438h.438zm1.75.438h-.438v.438h.438zm-.438.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.375 1.75h-.437v.875h.438zM3.062 5.688h-.437v.438h.438zm-.438-.875h-.436v.875h.438zm2.188.438h-.438v.438h.438zm-.438-.875h-.436v.875h.438z" fill="#000"/>
	<defs>
		<radialGradient id="a" cx=".75" cy=".5" r="1" fx=".75" fy=".5">
		<stop stop-color="#ff2c52" offset="30%"/>
		<stop stop-color="#ffe361" offset="70%"/>
		</radialGradient>
	</defs>
`;function _i(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ga}
	</svg>`}var Ja=T`
	<path d="M4.813.438v.438h-.438v.438h-.437v.438H3.5v.438h-.437v.875h-.438v.438H3.5v.875h.438v-.44h.875V3.5h.438v-.437h.438v-.438h.438v-.437h.438V.438z" fill="#d1cdd5"/>
	<path d="M1.313 3.938h.438v.438h.875v.875h.438v.438h.875v.438h.875v-.875h-.876v-.438H3.5v-.438h-.437v-.438h-.438V3.5h-.437v-.437H1.75v-.875H.875v.875h.438z" fill="#ffe361"/>
	<path d="M2.188 4.813h-.875v.875h.875zm-.875.875H.438v.875h.875z" fill="#ffe361"/>
	<path d="M4.813.438h-.438v.438h.438zm-.438.438h-.437v.438h.438zm-.437.437H3.5v.438h.438zM3.5 1.75h-.437v.438h.438zm-.437.438h-.438v.875h.438zm-.875 0H1.75v.875h.438zm-1.313 0H.438v.875h.438zm.438.875H.875v.875h.438zm3.5.875h-.875v.438h.875zm0 .875h-.875v.438h.875zm.438.438h-.438v.875h.438z" fill="#000"/>
	<path d="M6.563.438h-.438v1.75h.438z" fill="#847d8b"/>
	<path d="M.438 5.688H0v.875h.438zm4.375.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875z" fill="#000"/>
	<path d="M2.188 5.25h-.875v.438h.875zm-.875.875H.438v.438h.875z" fill="#ffb84b"/>
	<path d="M1.313 6.125v.438h.438v-.438h.438v-.438h-.876zm1.313-.875v-.875H1.75v-.437h-.437v.875h.875v.875h.875V5.25zm-1.313 0v-.438H.875v.438H.438v.438h.875zm0 1.313H.438v.438h.875zM1.75 1.75H.875v.438h.875zm1.313 2.188v.438h.438V3.5h-.876v.438z" fill="#000"/>
	<path d="M5.688 1.313H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.436v.438h.438zm-.436.436H3.5v.438h.438z" fill="#847d8b"/>
	<path d="M3.063 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.75 3.5h-.437v.438h.438zm-.437-.875H.875v.438h.438zm.875 1.313H1.75v.438h.438zm.875.875h-.438v.438h.438zm.438.438h-.438v.438h.438zm.875.438h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M3.938 4.375H3.5v.438h.438zM2.625 3.063h-.437v.438h.438zm3.938-.875h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438-3.5V.44h1.75v1.75h.438V0z" fill="#000"/>
	<path d="M4.813 5.25h-.438v.438h.438zm-.875-.438H3.5v.438h.438zM3.5 4.374h-.437v.438h.438zm-.437-.436h-.438v.438h.438zM2.625 3.5h-.437v.438h.438zm-.437-.437H1.75v.438h.438zM3.5 2.188h-.437v.438h1.313v-.438h-.438V1.75H3.5zM4.375.875v.438h-.437v.438h1.313v-.438h-.438V.875zm1.75-.438H4.812v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.125 2.188h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.873.436H3.5v.438h.438z" fill="#847d8b"/>
	<path d="M1.75 2.188h-.437v.438h.438zm0 2.625h-.437v.438h.438zm-.875.875H.438v.438h.438z" fill="#f0f0f0"/>
`;function zi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ja}
	</svg>`}var Qa=T`
	<path d="M5.688 2.625v-.437H5.25V1.75h-.438v-.437h-.438V.875h-.436V.438h-.875v.438h-.438v.438h-.437v.438H1.75v.438h-.437v.438H.875v.875H.438v2.188h.438v.438h.875v.438h3.5v-.438h.875v-.438h.438V3.5h-.438v-.875z" fill="#0abbff"/>
	<path d="M3.063 0v.438h.875V0zm-.438.438v.438h.438V.438zm1.313 0v.438h.438V.438zm.438.438v.438h.438V.875zm.438.438v.438h.438v-.439zm.438.438v.438h.438v-.44zm.438.438v.438h.438v-.44zm.438.438v.875h.438v-.878zm-5.69-.003V3.5h.438v-.875zM0 3.5v2.188h.438V3.5zm6.563 0v2.188h.438V3.5zM2.188.875v.438h.438V.875zm-.438.438v.438h.438v-.438zm-.437.437v.438h.438V1.75zm-.438.438v.438h.438v-.438zm-.438 3.5v.438h.438v-.438zm5.688 0v.438h.438v-.438zm-4.375.875v.438h3.5v-.438z" fill="#000"/>
	<path d="M1.75 6.125v.438h3.5v-.438z" fill="#4282d8"/>
	<path d="M.875 6.125v.438h.875v-.438zm5.25.438v-.438H5.25v.438z" fill="#000"/>
	<path d="M3.063.438v.438h.875V.438z" fill="#fff"/>
	<path opacity=".5" d="M4.813 3.5v-.437h-.438v-.438h-.437v-.437h-.875v.438h-.438v.438h-.437v.438H1.75v1.313h.438v.438h2.625v-.438h.438V3.5z" fill="#fff"/>
	<path d="M2.625.875v.438h.438V.875zm-.437.438v.438h.438v-.438zm.438.438v.438h.438V1.75zM1.75 1.75v.438h.438V1.75zm-.437.438v.438h.438v-.438zm-.438.437V3.5h.438v-.875zM.438 3.5v.875h.438V3.5z" fill="#fff"/>
	<path d="M5.25 2.188v.438h.438v-.438zm.438.438v.875h.438v-.876zm.438.875v1.75h-.438v.438H5.25v.438h.875v-.438h.438V3.5zM.875 6.125h.875v-.438H.875z" fill="#4282d8"/>
`;function bi(e={}){return n`<svg
		${E(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Qa}
	</svg>`}var er=globalThis.$discordMessage??{};function pt(){return er}var Zi={blue:"https://cdn.discordapp.com/embed/avatars/0.png",gray:"https://cdn.discordapp.com/embed/avatars/1.png",green:"https://cdn.discordapp.com/embed/avatars/2.png",orange:"https://cdn.discordapp.com/embed/avatars/3.png",red:"https://cdn.discordapp.com/embed/avatars/4.png",pink:"https://cdn.discordapp.com/embed/avatars/5.png"},Yi=pt().avatars??{},Pe=Object.assign(Zi,Yi,{default:Zi[Yi.default]??Yi.default??Zi.blue}),vt=pt().profiles??{},Rs=pt().defaultTheme==="light"?"light":"dark",Us=pt().defaultMode==="compact"?"compact":"cozy",Ls=pt().defaultBackground==="none"?"none":"discord",Fs=new Map([["heart",ri()],["crystal",ei()],["diamond",ti()],["explosion",ii()],["flame",si()],["flower",ai()],["key",oi()],["leaf",ni()],["lightning",hi()],["magic",li()],["moon",ci()],["mushroom",di()],["mythical",mi()],["ornament",fi()],["plasma",pi()],["rock",vi()],["shell",ui()],["skull",gi()],["sun",_i()],["sword",zi()],["water",bi()]]);var tr=T`
	<path
		fill="currentColor"
		d="M18.91 12.98a5.45 5.45 0 0 1 2.18 6.2c-.1.33-.09.68.1.96l.83 1.32a1 1 0 0 1-.84 1.54h-5.5A5.6 5.6 0 0 1 10 17.5a5.6 5.6 0 0 1 5.68-5.5c1.2 0 2.32.36 3.23.98Z"
	/>
	<path
		fill="currentColor"
		d="M19.24 10.86c.32.16.72-.02.74-.38L20 10c0-4.42-4.03-8-9-8s-9 3.58-9 8c0 1.5.47 2.91 1.28 4.11.14.21.12.49-.06.67l-1.51 1.51A1 1 0 0 0 2.4 18h5.1a.5.5 0 0 0 .49-.5c0-4.2 3.5-7.5 7.68-7.5 1.28 0 2.5.3 3.56.86Z"
	/>
`;function Ki(e={}){return n`<svg
		${E(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 20 20"
		xmlns="http://www.w3.org/2000/svg"
	>
		${tr}
	</svg>`}var ir=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M10.99 3.16A1 1 0 1 0 9 2.84L8.15 8H4a1 1 0 0 0 0 2h3.82l-.67 4H3a1 1 0 1 0 0 2h3.82l-.8 4.84a1 1 0 0 0 1.97.32L8.85 16h4.97l-.8 4.84a1 1 0 0 0 1.97.32l.86-5.16H20a1 1 0 1 0 0-2h-3.82l.67-4H21a1 1 0 1 0 0-2h-3.82l.8-4.84a1 1 0 1 0-1.97-.32L15.15 8h-4.97l.8-4.84ZM14.15 14l.67-4H9.85l-.67 4h4.97Z"
	/>
`;function Xi(e={}){return n`<svg
		${E(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ir}
	</svg>`}var sr=T`
	<path
		fill="currentColor"
		d="M12 2.81a1 1 0 0 1 0-1.41l.36-.36a1 1 0 0 1 1.41 0l9.2 9.2a1 1 0 0 1 0 1.4l-.7.7a1 1 0 0 1-1.3.13l-9.54-6.72a1 1 0 0 1-.08-1.58l1-1L12 2.8ZM12 21.2a1 1 0 0 1 0 1.41l-.35.35a1 1 0 0 1-1.41 0l-9.2-9.19a1 1 0 0 1 0-1.41l.7-.7a1 1 0 0 1 1.3-.12l9.54 6.72a1 1 0 0 1 .07 1.58l-1 1 .35.36ZM15.66 16.8a1 1 0 0 1-1.38.28l-8.49-5.66A1 1 0 1 1 6.9 9.76l8.49 5.65a1 1 0 0 1 .27 1.39ZM17.1 14.25a1 1 0 1 0 1.11-1.66L9.73 6.93a1 1 0 0 0-1.11 1.66l8.49 5.66Z"
	/>
`;function Gi(e={}){return n`<svg
		${E(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${sr}
	</svg>`}var ar=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M6 9h1V6a5 5 0 0 1 10 0v3h1a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3Zm9-3v3H9V6a3 3 0 1 1 6 0Zm-1 8a2 2 0 0 1-1 1.73V18a1 1 0 1 1-2 0v-2.27A2 2 0 1 1 14 14Z"
	/>
`;function Ji(e={}){return n`<svg
		${E(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ar}
	</svg>`}var rr=T`
	<path
		fill="currentColor"
		d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM15.1 20.75c-.58.14-1.1-.33-1.1-.92v-.03c0-.5.37-.92.85-1.05a7 7 0 0 0 0-13.5A1.11 1.11 0 0 1 14 4.2v-.03c0-.6.52-1.06 1.1-.92a9 9 0 0 1 0 17.5Z"
	/>
	<path
		fill="currentColor"
		d="M15.16 16.51c-.57.28-1.16-.2-1.16-.83v-.14c0-.43.28-.8.63-1.02a3 3 0 0 0 0-5.04c-.35-.23-.63-.6-.63-1.02v-.14c0-.63.59-1.1 1.16-.83a5 5 0 0 1 0 9.02Z"
	/>
`;function Qi(e={}){return n`<svg
		${E(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${rr}
	</svg>`}var xt=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},Oe=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},Ee=kt("light-theme"),je=kt("compact-mode"),es=kt("no-background"),ul=(()=>{let e=[ie("discord-messages")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[];var J=class extends a{static{t=this}static{let S=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[Et({context:Ee}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],y=[Et({context:es}),p({type:Boolean,reflect:!0,attribute:"no-background"})],o=[Et({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],b=[p({reflect:!0,attribute:"channel-type"})],z=[p({reflect:!0,attribute:"channel-name"})],xt(this,null,c,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(k)=>("lightTheme"in k),get:(k)=>k.lightTheme,set:(k,Y)=>{k.lightTheme=Y}},metadata:S},r,l),xt(this,null,y,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(k)=>("noBackground"in k),get:(k)=>k.noBackground,set:(k,Y)=>{k.noBackground=Y}},metadata:S},_,h),xt(this,null,o,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(k)=>("compactMode"in k),get:(k)=>k.compactMode,set:(k,Y)=>{k.compactMode=Y}},metadata:S},H,g),xt(this,null,b,{kind:"accessor",name:"channelType",static:!1,private:!1,access:{has:(k)=>("channelType"in k),get:(k)=>k.channelType,set:(k,Y)=>{k.channelType=Y}},metadata:S},v,m),xt(this,null,z,{kind:"accessor",name:"channelName",static:!1,private:!1,access:{has:(k)=>("channelName"in k),get:(k)=>k.channelName,set:(k,Y)=>{k.channelName=Y}},metadata:S},U,N),xt(null,i={value:t},e,{kind:"class",name:t.name,metadata:S},null,s),J=t=i.value,S)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:S})}static styles=te`
		:host {
			color: #fff;
			background-color: #36393e;
			display: block;
			font-size: 16px;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			line-height: 170%;
			border: 1px solid rgba(255, 255, 255, 0.05);
		}

		:host([light-theme]) {
			color: #747f8d;
			background-color: #fff;
			border-color: #dedede;
		}

		:host([no-background]) {
			background-color: unset;
		}

		::slotted(*) {
			padding-top: 0.125rem;
			padding-bottom: 0.125rem;
		}

		::slotted(*:first-child) {
			margin-top: 0.5rem;
		}

		::slotted(*:not(:first-child)) {
			margin-top: 1.0625rem;
		}

		:host([compact-mode]) ::slotted(*:not(:first-child)) {
			margin-top: unset;
		}

		::slotted(*:last-child) {
			margin-bottom: 0.5rem;
			border-bottom-width: 0;
		}

		:host .discord-channel-header {
			display: flex;
			align-items: center;
			padding: 0.5rem 1rem;
			box-shadow:
				0 2px 0 0 rgba(0, 0, 0, 0.05),
				0 1.5px 0 0 rgba(0, 0, 0, 0.05),
				0 1px 0 0 rgba(0, 0, 0, 0.16);
		}

		:host .discord-channel-icon {
			height: 24px;
			width: auto;
			margin: 0 8px;
			position: relative;
			flex: 0 0 auto;
			color: #80848e;
		}

		:host([light-theme]) .discord-channel-icon {
			color: #6d6f78;
		}

		:host .discord-channel-name {
			margin: 0 8px 0 0;
			flex: 0 0 auto;
			min-width: auto;
		}
	`;#e=Oe(this,r,!1);get lightTheme(){return this.#e}set lightTheme(S){this.#e=S}#t=(Oe(this,l),Oe(this,_,!1));get noBackground(){return this.#t}set noBackground(S){this.#t=S}#i=(Oe(this,h),Oe(this,H,!1));get compactMode(){return this.#i}set compactMode(S){this.#i=S}#s=(Oe(this,g),Oe(this,v,void 0));get channelType(){return this.#s}set channelType(S){this.#s=S}#a=(Oe(this,m),Oe(this,U,void 0));get channelName(){return this.#a}set channelName(S){this.#a=S}connectedCallback(){if(super.connectedCallback(),this.lightTheme||Rs==="light"&&this.lightTheme)this.lightTheme=!0;if(this.compactMode||Us==="compact"&&this.compactMode)this.compactMode=!0;if(this.noBackground||Ls==="none"&&this.noBackground)this.noBackground=!0}render(){let S;switch(this.channelType){case"text":S=n`${Xi()}`;break;case"voice":S=n`${Qi()}`;break;case"locked":S=n`${Ji()}`;break;case"thread":S=n`${Gi()}`;break;case"forum":S=n`${Ki()}`;break}return n`
			${I(this.channelType&&this.channelName,()=>n`<div class="discord-channel-header">
						<div class="discord-channel-icon">${S}</div>
						<div class="discord-channel-name">${this.channelName}</div>
					</div>`)}
			<slot></slot>
		`}constructor(){super(...arguments);Oe(this,N)}static{Oe(t,s)}};return J=t})();class Ws extends ft{constructor(e){super(e);if(e.type!==bt.ATTRIBUTE||e.name!=="class"||e.strings?.length>2)throw Error("`classMap()` can only be used in the `class` attribute and must be the only part in the attribute.")}render(e){return" "+Object.keys(e).filter((i)=>e[i]).join(" ")+" "}update(e,[i]){if(this._previousClasses===void 0){if(this._previousClasses=new Set,e.strings!==void 0)this._staticClasses=new Set(e.strings.join(" ").split(/\s/).filter((t)=>t!==""));for(let t in i)if(i[t]&&!this._staticClasses?.has(t))this._previousClasses.add(t);return this.render(i)}let s=e.element.classList;for(let t of this._previousClasses)if(!(t in i))s.remove(t),this._previousClasses.delete(t);for(let t in i){let a=!!i[t];if(a!==this._previousClasses.has(t)&&!this._staticClasses?.has(t))if(a)s.add(t),this._previousClasses.add(t);else s.remove(t),this._previousClasses.delete(t)}return Ae}}var Le=yt(Ws);var Z=(e)=>e??re;class ts extends Error{constructor(e){super(e);this.name="DiscordComponentsError"}}var or=new Intl.DateTimeFormat("en-US",{day:"2-digit",month:"2-digit",year:"numeric"}),nr=new Intl.DateTimeFormat("en-US",{hour12:!0,hour:"2-digit",minute:"2-digit"}),hr=new Intl.DateTimeFormat("en-US",{hour12:!1,hour:"2-digit",minute:"2-digit"}),lr=(e)=>{if(!(e instanceof Date))return e;return or.format(e)},cr=(e,i=!1)=>{if(!(e instanceof Date))return e;if(i)return hr.format(e);return nr.format(e)};function Mt(e,i=!1,s=!1){if(!(e instanceof Date)&&typeof e!=="string")throw TypeError("Timestamp prop must be a Date object or a string.");return i?cr(e,s):lr(e)}var dr=/(?:<(?<animated>a)?:(?<name>\w{2,32}):)?(?<id>\d{17,21})>?/;function yi(e){let i=pt().emojis?.[e];if(i)return i;let s=dr.exec(e);if(s?.groups){let{name:t,id:a,animated:c}=s.groups;return{name:t,url:`https://cdn.discordapp.com/emojis/${a}.${c?"gif":"png"}`}}return}function xi(e){if(!e)return;return Fs.get(e)??e}var mr=T`
	<path d="M7.4,11.17,4,8.62,5,7.26l2,1.53L10.64,4l1.36,1Z" fill="currentColor" />
`;function Ne(e={}){return n`<svg
		${E(e)}
		class="discord-application-tag-verified"
		aria-label="Verified App"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 16 15.2"
		xmlns="http://www.w3.org/2000/svg"
	>
		${mr}
	</svg>`}var is=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},Nt=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},Nl=(()=>{let e=[ie("discord-verified-author-tag")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[];var o=class extends a{static{t=this}static{let H=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p({type:Boolean})],y=[ne({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],is(this,null,c,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(g)=>("verified"in g),get:(g)=>g.verified,set:(g,b)=>{g.verified=b}},metadata:H},r,l),is(this,null,y,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(g)=>("compactMode"in g),get:(g)=>g.compactMode,set:(g,b)=>{g.compactMode=b}},metadata:H},_,h),is(null,i={value:t},e,{kind:"class",name:t.name,metadata:H},null,s),o=t=i.value,H)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:H})}static styles=te`
		:host {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			margin-left: 4px;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;
			display: inline-flex;
			align-items: center;
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host .discord-application-tag-verified {
			display: inline-block;
			width: 0.9375rem;
			height: 0.9375rem;
			margin-left: -0.25rem;
		}

		:host([compact-mode]) {
			padding-left: 10px;
			padding-right: 4px;
			margin-right: 0.25rem;
			margin-left: 0px !important;
			margin-top: 0px !important;
		}

		:host([compact-mode]) .discord-application-tag-verified {
			margin-right: 0.7em;
			margin-left: -0.7em;
		}
	`;#e=Nt(this,r,!1);get verified(){return this.#e}set verified(H){this.#e=H}#t=(Nt(this,l),Nt(this,_,!1));get compactMode(){return this.#t}set compactMode(H){this.#t=H}render(){return n`${I(this.verified,()=>Ne())}App`}constructor(){super(...arguments);Nt(this,h)}static{Nt(t,s)}};return o=t})();var qs="important",Zs=" !"+qs,fr=0-Zs.length;class Ys extends ft{constructor(e){super(e);if(e.type!==bt.ATTRIBUTE||e.name!=="style"||e.strings?.length>2)throw Error("The `styleMap` directive must be used in the `style` attribute and must be the only part in the attribute.")}render(e){return Object.keys(e).reduce((i,s)=>{let t=e[s];if(t==null)return i;return s=s.includes("-")?s:s.replace(/(?:^(webkit|moz|ms|o)|)(?=[A-Z])/g,"-$&").toLowerCase(),i+`${s}:${t};`},"")}update(e,[i]){let{style:s}=e.element;if(this._previousStyleProperties===void 0)return this._previousStyleProperties=new Set(Object.keys(i)),this.render(i);for(let t of this._previousStyleProperties)if(i[t]==null)if(this._previousStyleProperties.delete(t),t.includes("-"))s.removeProperty(t);else s[t]=null;for(let t in i){let a=i[t];if(a!=null){this._previousStyleProperties.add(t);let c=typeof a==="string"&&a.endsWith(Zs);if(t.includes("-")||c)s.setProperty(t,c?a.slice(0,fr):a,c?qs:"");else s[t]=a}}return Ae}}var Be=yt(Ys);var He=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},ee=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},s3=(()=>{let e=[ie("discord-author-info")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[],Y,L=[],j=[],Q,le=[],ce=[],de,me=[],fe=[],pe,ve=[],ue=[],ge,_e=[],ze=[],be,ye=[],xe=[],Me,O=[],M=[];var W=class extends a{static{t=this}static{let A=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p()],y=[p({type:Boolean})],o=[p({type:Boolean})],b=[p({type:Boolean,attribute:"official-app"})],z=[p({type:Boolean})],J=[p({attribute:"role-color"})],Y=[p({attribute:"role-icon"})],Q=[p({attribute:"role-name"})],de=[p({attribute:"clan-icon"})],pe=[p({attribute:"clan-tag"})],ge=[p({type:Boolean})],be=[ne({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],Me=[ne({context:Ee}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],He(this,null,c,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(x)=>("author"in x),get:(x)=>x.author,set:(x,q)=>{x.author=q}},metadata:A},r,l),He(this,null,y,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(x)=>("bot"in x),get:(x)=>x.bot,set:(x,q)=>{x.bot=q}},metadata:A},_,h),He(this,null,o,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(x)=>("server"in x),get:(x)=>x.server,set:(x,q)=>{x.server=q}},metadata:A},H,g),He(this,null,b,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(x)=>("officialApp"in x),get:(x)=>x.officialApp,set:(x,q)=>{x.officialApp=q}},metadata:A},v,m),He(this,null,z,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(x)=>("op"in x),get:(x)=>x.op,set:(x,q)=>{x.op=q}},metadata:A},U,N),He(this,null,J,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(x)=>("roleColor"in x),get:(x)=>x.roleColor,set:(x,q)=>{x.roleColor=q}},metadata:A},S,k),He(this,null,Y,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(x)=>("roleIcon"in x),get:(x)=>x.roleIcon,set:(x,q)=>{x.roleIcon=q}},metadata:A},L,j),He(this,null,Q,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(x)=>("roleName"in x),get:(x)=>x.roleName,set:(x,q)=>{x.roleName=q}},metadata:A},le,ce),He(this,null,de,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(x)=>("clanIcon"in x),get:(x)=>x.clanIcon,set:(x,q)=>{x.clanIcon=q}},metadata:A},me,fe),He(this,null,pe,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(x)=>("clanTag"in x),get:(x)=>x.clanTag,set:(x,q)=>{x.clanTag=q}},metadata:A},ve,ue),He(this,null,ge,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(x)=>("verified"in x),get:(x)=>x.verified,set:(x,q)=>{x.verified=q}},metadata:A},_e,ze),He(this,null,be,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(x)=>("compactMode"in x),get:(x)=>x.compactMode,set:(x,q)=>{x.compactMode=q}},metadata:A},ye,xe),He(this,null,Me,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(x)=>("lightTheme"in x),get:(x)=>x.lightTheme,set:(x,q)=>{x.lightTheme=q}},metadata:A},O,M),He(null,i={value:t},e,{kind:"class",name:t.name,metadata:A},null,s),W=t=i.value,A)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:A})}static styles=te`
		:host {
			display: inline-flex;
			align-items: center;
			font-size: 16px;
			text-underline-offset: 1px;
			margin-right: 0.25rem;
		}

		:host .discord-author-username {
			color: #fff;
			font-size: 1em;
			font-weight: 500;
		}

		:host .discord-author-username:hover {
			text-decoration: underline;
			cursor: pointer;
		}

		:host([light-theme]) .discord-author-username {
			color: #23262a;
		}

		:host .discord-clan-tag {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.54);
			color: #fff;
			font-size: 12px;
			font-weight: 500;
			margin-left: 0.25rem;
			border-radius: 4px;
			line-height: 100%;
			text-transform: uppercase;
			display: inline-flex;
			width: max-content;
			gap: 0.25rem;
			justify-content: space-between;
			align-items: center;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			height: 1.2rem;
			min-width: 45px;
			line-height: 1rem !important;
			transition: background-color 100ms ease-in-out;
			cursor: pointer;
		}

		:host .discord-clan-tag:hover {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.34);
		}

		:host([light-theme]) .discord-clan-tag {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.09);
			color: #000;
		}

		:host([light-theme]) .discord-clan-tag:hover {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host([compact-mode]) .discord-clan-tag {
			margin-left: 0rem;
		}

		:host .discord-clan-tag span,
		:host .discord-clan-tag svg,
		:host .discord-clan-tag img {
			user-select: none;
			-webkit-user-select: none;
		}

		:host .discord-application-tag {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: inline-flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host .discord-official-application {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			margin-left: 4px;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host([compact-mode]) .discord-official-application {
			margin-right: 5px;
			margin-left: 0px !important;
		}

		:host .discord-application-tag.discord-application-tag-op {
			background-color: #c9cdfb;
			color: #4752c4;
			border-radius: 0.4rem;
		}

		:host .discord-author-role-icon {
			margin-left: 0.25rem;
			vertical-align: top;
			height: calc(1rem + 4px);
			width: calc(1rem + 4px);
		}

		:host([compact-mode]) .discord-author-username {
			margin-right: 0.25rem;
		}

		:host([compact-mode]) .discord-application-tag {
			padding-left: 10px;
			padding-right: 4px;
			margin-right: 0.25rem;
		}
	`;#e=ee(this,r,void 0);get author(){return this.#e}set author(A){this.#e=A}#t=(ee(this,l),ee(this,_,!1));get bot(){return this.#t}set bot(A){this.#t=A}#i=(ee(this,h),ee(this,H,!1));get server(){return this.#i}set server(A){this.#i=A}#s=(ee(this,g),ee(this,v,!1));get officialApp(){return this.#s}set officialApp(A){this.#s=A}#a=(ee(this,m),ee(this,U,!1));get op(){return this.#a}set op(A){this.#a=A}#r=(ee(this,N),ee(this,S,void 0));get roleColor(){return this.#r}set roleColor(A){this.#r=A}#o=(ee(this,k),ee(this,L,void 0));get roleIcon(){return this.#o}set roleIcon(A){this.#o=A}#n=(ee(this,j),ee(this,le,void 0));get roleName(){return this.#n}set roleName(A){this.#n=A}#h=(ee(this,ce),ee(this,me,void 0));get clanIcon(){return this.#h}set clanIcon(A){this.#h=A}#l=(ee(this,fe),ee(this,ve,void 0));get clanTag(){return this.#l}set clanTag(A){this.#l=A}#c=(ee(this,ue),ee(this,_e,!1));get verified(){return this.#c}set verified(A){this.#c=A}#d=(ee(this,ze),ee(this,ye,!1));get compactMode(){return this.#d}set compactMode(A){this.#d=A}#m=(ee(this,xe),ee(this,O,!1));get lightTheme(){return this.#m}set lightTheme(A){this.#m=A}render(){let A=xi(this.clanIcon),x=this.clanTag?.slice(0,4);return n`${I(this.compactMode,()=>null,()=>n`<span class="discord-author-username" style="${Be({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${I(this.roleIcon&&!this.compactMode,()=>n`<img
					class="discord-author-role-icon"
					src=${Z(this.roleIcon)}
					height="20"
					width="20"
					alt=${Z(this.roleName)}
					draggable="false"
				/>`)}
		${I(this.bot&&!this.server&&!this.officialApp,()=>n`<discord-verified-author-tag .verified=${this.verified}></discord-verified-author-tag>`)}
		${I(this.server&&!this.bot&&!this.officialApp,()=>n`<span class="discord-application-tag">Server</span>`)}
		${I(this.officialApp&&!this.server&&!this.bot,()=>n`<span class="discord-official-application">${Ne()}OFFICIAL</span>`)}
		${I(this.op,()=>n`<span class="discord-application-tag discord-application-tag-op">OP</span>`)}
		${I(this.compactMode,()=>n`<span class="discord-author-username" style="${Be({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${I(this.clanIcon&&this.clanTag&&this.clanTag?.length>0,()=>n`
				<span class="discord-clan-tag">
					${A==="string"?n`<img srcset=${Z(A)} alt=${Z(x)} width="12" height="12" draggable="false" />`:A}
					<span>${x}</span>
				</span>
			`)} `}constructor(){super(...arguments);ee(this,M)}static{ee(t,s)}};return W=t})();var pr=T`
 	<path 
		fill="currentColor" 
 		d="M15.56 11.77c.2-.1.44.02.44.23a4 4 0 1 1-4-4c.21 0 .33.25.23.44a2.5 2.5 0 0 0 3.32 3.32Z"
 	/>
  	<path 
		fill="currentColor" 
  		fill-rule="evenodd" 
  		d="M22.89 11.7q.105.3 0 .6C22.27 13.9 19.1 21 12 21c-7.11 0-10.27-7.11-10.89-8.7a.83.83 0 0 1 0-.6C1.73 10.1 4.9 3 12 3c7.11 0 10.27 7.11 10.89 8.7m-4.5-3.62A15.1 15.1 0 0 1 20.85 12c-.38.88-1.18 2.47-2.46 3.92C16.87 17.62 14.8 19 12 19s-4.87-1.38-6.39-3.08A15.1 15.1 0 0 1 3.15 12c.38-.88 1.18-2.47 2.46-3.92C7.13 6.38 9.2 5 12 5s4.87 1.38 6.39 3.08" 
  		clip-rule="evenodd"
  	/>
`;function ss(e={}){return n`<svg
		${E(e)}
		class="discord-message-ephemeral-icon"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${pr}
	</svg>`}var se=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},B=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},b3=(()=>{let e=[ie("discord-message")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[],Y,L=[],j=[],Q,le=[],ce=[],de,me=[],fe=[],pe,ve=[],ue=[],ge,_e=[],ze=[],be,ye=[],xe=[],Me,O=[],M=[],W,A=[],x=[],q,Ze=[],Ye=[],Ke,Xe=[],Ge=[],Je,Qe=[],et=[],tt,it=[],st=[],at,D=[],u=[],P,Fe=[],rt=[],nt,V=[],f=[],R,Lt=[],Ht=[],$e,Ft=[],ls=[],cs,ds=[],ms=[];var fs=class extends a{static{t=this}static{let w=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p()],y=[p()],o=[p()],b=[p({type:Boolean})],z=[p({type:Boolean})],J=[p({type:Boolean,attribute:"official-app"})],Y=[p({type:Boolean})],Q=[p({type:Boolean})],de=[p({type:Boolean})],pe=[p({attribute:"role-color"})],ge=[p({attribute:"role-icon"})],be=[p({attribute:"role-name"})],Me=[p({attribute:"clan-icon"})],W=[p({attribute:"clan-tag"})],q=[p({type:Boolean,reflect:!0})],Ke=[p({type:Boolean,reflect:!0})],Je=[p({type:String,converter:(d)=>Mt(d,!1,!1),attribute:!0})],tt=[p({type:Boolean,attribute:"twenty-four"})],at=[p({type:Boolean,attribute:"message-body-only"})],P=[ne({context:Ee}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],nt=[ne({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],R=[ne({context:es}),p({type:Boolean,reflect:!0,attribute:"no-background"})],$e=[p({type:Boolean,reflect:!0,attribute:"has-thread"})],cs=[p({reflect:!1,attribute:"dismiss-message-clicked"})],se(this,null,c,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(d)=>("profile"in d),get:(d)=>d.profile,set:(d,C)=>{d.profile=C}},metadata:w},r,l),se(this,null,y,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(d)=>("author"in d),get:(d)=>d.author,set:(d,C)=>{d.author=C}},metadata:w},_,h),se(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(d)=>("avatar"in d),get:(d)=>d.avatar,set:(d,C)=>{d.avatar=C}},metadata:w},H,g),se(this,null,b,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(d)=>("bot"in d),get:(d)=>d.bot,set:(d,C)=>{d.bot=C}},metadata:w},v,m),se(this,null,z,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(d)=>("server"in d),get:(d)=>d.server,set:(d,C)=>{d.server=C}},metadata:w},U,N),se(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(d)=>("officialApp"in d),get:(d)=>d.officialApp,set:(d,C)=>{d.officialApp=C}},metadata:w},S,k),se(this,null,Y,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(d)=>("verified"in d),get:(d)=>d.verified,set:(d,C)=>{d.verified=C}},metadata:w},L,j),se(this,null,Q,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(d)=>("op"in d),get:(d)=>d.op,set:(d,C)=>{d.op=C}},metadata:w},le,ce),se(this,null,de,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(d)=>("edited"in d),get:(d)=>d.edited,set:(d,C)=>{d.edited=C}},metadata:w},me,fe),se(this,null,pe,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(d)=>("roleColor"in d),get:(d)=>d.roleColor,set:(d,C)=>{d.roleColor=C}},metadata:w},ve,ue),se(this,null,ge,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(d)=>("roleIcon"in d),get:(d)=>d.roleIcon,set:(d,C)=>{d.roleIcon=C}},metadata:w},_e,ze),se(this,null,be,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(d)=>("roleName"in d),get:(d)=>d.roleName,set:(d,C)=>{d.roleName=C}},metadata:w},ye,xe),se(this,null,Me,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(d)=>("clanIcon"in d),get:(d)=>d.clanIcon,set:(d,C)=>{d.clanIcon=C}},metadata:w},O,M),se(this,null,W,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(d)=>("clanTag"in d),get:(d)=>d.clanTag,set:(d,C)=>{d.clanTag=C}},metadata:w},A,x),se(this,null,q,{kind:"accessor",name:"highlight",static:!1,private:!1,access:{has:(d)=>("highlight"in d),get:(d)=>d.highlight,set:(d,C)=>{d.highlight=C}},metadata:w},Ze,Ye),se(this,null,Ke,{kind:"accessor",name:"ephemeral",static:!1,private:!1,access:{has:(d)=>("ephemeral"in d),get:(d)=>d.ephemeral,set:(d,C)=>{d.ephemeral=C}},metadata:w},Xe,Ge),se(this,null,Je,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(d)=>("timestamp"in d),get:(d)=>d.timestamp,set:(d,C)=>{d.timestamp=C}},metadata:w},Qe,et),se(this,null,tt,{kind:"accessor",name:"twentyFour",static:!1,private:!1,access:{has:(d)=>("twentyFour"in d),get:(d)=>d.twentyFour,set:(d,C)=>{d.twentyFour=C}},metadata:w},it,st),se(this,null,at,{kind:"accessor",name:"messageBodyOnly",static:!1,private:!1,access:{has:(d)=>("messageBodyOnly"in d),get:(d)=>d.messageBodyOnly,set:(d,C)=>{d.messageBodyOnly=C}},metadata:w},D,u),se(this,null,P,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(d)=>("lightTheme"in d),get:(d)=>d.lightTheme,set:(d,C)=>{d.lightTheme=C}},metadata:w},Fe,rt),se(this,null,nt,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(d)=>("compactMode"in d),get:(d)=>d.compactMode,set:(d,C)=>{d.compactMode=C}},metadata:w},V,f),se(this,null,R,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(d)=>("noBackground"in d),get:(d)=>d.noBackground,set:(d,C)=>{d.noBackground=C}},metadata:w},Lt,Ht),se(this,null,$e,{kind:"accessor",name:"hasThread",static:!1,private:!1,access:{has:(d)=>("hasThread"in d),get:(d)=>d.hasThread,set:(d,C)=>{d.hasThread=C}},metadata:w},Ft,ls),se(this,null,cs,{kind:"accessor",name:"dismissMessageClicked",static:!1,private:!1,access:{has:(d)=>("dismissMessageClicked"in d),get:(d)=>d.dismissMessageClicked,set:(d,C)=>{d.dismissMessageClicked=C}},metadata:w},ds,ms),se(null,i={value:t},e,{kind:"class",name:t.name,metadata:w},null,s),fs=t=i.value,w)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:w})}static styles=te`
		:host {
			color: #dcddde;
			display: flex;
			flex-direction: column;
			font-size: 0.9em;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;

			position: relative;
			word-wrap: break-word;
			-webkit-user-select: text;
			-moz-user-select: text;
			-ms-user-select: text;
			user-select: text;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			min-height: 1.375rem;
			padding-left: 1em;
			padding-right: 48px;
			margin-top: inherit;
			margin-bottom: inherit;
			line-height: 16px;
		}

		.discord-message-inner {
			display: flex;
			position: relative;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
		}

		.discord-message-inner-center {
			align-items: center;
		}

		:host([message-body-only]) {
			margin-top: 0px !important;
			padding-top: 0.125rem !important;
			padding-bottom: 0.0625rem !important;
		}

		:host([highlight]),
		:host([ephemeral]) {
			padding-right: 5px;
			position: relative;
		}

		:host([highlight])::before,
		:host([ephemeral])::before {
			content: '';
			position: absolute;
			display: block;
			top: 0;
			left: 0;
			bottom: 0;
			pointer-events: none;
			width: 2px;
		}

		:host([highlight]) {
			background-color: rgba(250, 166, 26, 0.1);
		}

		:host([highlight][light-theme]) {
			background-color: rgba(250, 166, 26, 0.1);
		}

		:host([highlight])::before {
			background-color: #faa61a;
		}

		:host([light-theme][highlight])::before {
			background-color: #af7615;
		}

		:host([ephemeral]) {
			background-color: rgba(88, 101, 242, 0.05);
		}

		:host([ephemeral]:hover) {
			background-color: rgba(88, 101, 242, 0.1);
		}

		:host([ephemeral])::before {
			background-color: #5865f2;
		}

		:host([light-theme]) {
			color: #2e3338;
			border-color: #eceeef;
		}

		.discord-author-avatar {
			margin-right: 16px;
			margin-top: 5px;
			min-width: 40px;
			z-index: 1;
			display: flex;
		}

		.discord-author-avatar img {
			width: 40px;
			height: 40px;
			border-radius: 50%;
			cursor: pointer;
		}

		.discord-message-timestamp {
			color: #72767d;
			font-size: 12px;
			margin-left: 3px;
		}

		.discord-message-body-only-indent {
			width: 56px;
		}

		:host(:hover) .discord-message-timestamp-hover::before {
			content: attr(datetime);
		}

		:host([light-theme]) .discord-message-timestamp {
			color: #747f8d;
		}

		.discord-message-edited {
			color: #72767d;
			font-size: 10px;
		}

		:host([light-theme]) .discord-message-edited {
			color: #99aab5;
		}

		.discord-message-content {
			width: 100%;
			line-height: 160%;
			font-weight: normal;
			padding-top: 2px;
		}

		.discord-message-body {
			font-size: 1rem;
			font-weight: 400;
			word-break: break-word;
			position: relative;
		}

		:host([light-theme]) .discord-message-timestamp,
		:host([compact-mode]) .discord-message:hover .discord-message-timestamp {
			color: #99aab5;
		}

		:host([light-theme][compact-mode]).discord-message-timestamp {
			color: #d1d9de;
		}

		:host([compact-mode]) .discord-message-timestamp {
			display: inline-block;
			width: 3.1rem;
			text-align: right;
			font-size: 0.6875rem;
			line-height: 1.375rem;
			margin-right: 0.375rem;
			margin-left: 0;
			text-indent: 0;
		}

		:host([compact-mode]) .discord-message-body {
			line-height: 1.375rem;
			padding-left: 10px;
			margin-left: -6px;
		}

		:host([compact-mode]) .discord-message-compact-indent {
			padding-left: 10px;
		}

		:host .discord-message-markup {
			font-size: 1rem;
			line-height: 1.375rem;
			word-wrap: break-word;
			user-select: text;
			font-weight: 400;
			display: inline;
		}

		:host(:hover) {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host([highlight]:hover) {
			background-color: hsl(40 calc(1 * 86.4%) 56.9%/0.08);
		}

		:host([has-thread]):after {
			width: 2rem;
			left: 2.2rem;
			top: 4.8rem;
			border-left: 2px solid #4f545c !important;
			border-bottom: 2px solid #4f545c !important;
			border-bottom-left-radius: 8px !important;
			bottom: 29px;
			content: '';
			position: absolute;
		}

		:host([light-theme][has-Thread]):after {
			border-color: #747f8d !important;
		}

		.discord-message-ephemeral {
			margin-top: 4px;
			font-size: 12px;
			font-weight: 400;
			color: #72767d;
		}

		:host([light-theme]) .discord-message-ephemeral {
			color: #747f8d;
		}

		.discord-message-ephemeral .discord-message-ephemeral-link {
			color: #00aff4;
			font-weight: 500;
			cursor: pointer;
		}

		.discord-message-ephemeral .discord-message-ephemeral-link:hover {
			text-decoration: underline;
		}

		.discord-message-ephemeral .discord-message-ephemeral-icon {
			margin-right: 4px;
			vertical-align: text-bottom;
		}
	`;#e=B(this,r,void 0);get profile(){return this.#e}set profile(w){this.#e=w}#t=(B(this,l),B(this,_,"User"));get author(){return this.#t}set author(w){this.#t=w}#i=(B(this,h),B(this,H,void 0));get avatar(){return this.#i}set avatar(w){this.#i=w}#s=(B(this,g),B(this,v,!1));get bot(){return this.#s}set bot(w){this.#s=w}#a=(B(this,m),B(this,U,!1));get server(){return this.#a}set server(w){this.#a=w}#r=(B(this,N),B(this,S,!1));get officialApp(){return this.#r}set officialApp(w){this.#r=w}#o=(B(this,k),B(this,L,!1));get verified(){return this.#o}set verified(w){this.#o=w}#n=(B(this,j),B(this,le,!1));get op(){return this.#n}set op(w){this.#n=w}#h=(B(this,ce),B(this,me,!1));get edited(){return this.#h}set edited(w){this.#h=w}#l=(B(this,fe),B(this,ve,void 0));get roleColor(){return this.#l}set roleColor(w){this.#l=w}#c=(B(this,ue),B(this,_e,void 0));get roleIcon(){return this.#c}set roleIcon(w){this.#c=w}#d=(B(this,ze),B(this,ye,void 0));get roleName(){return this.#d}set roleName(w){this.#d=w}#m=(B(this,xe),B(this,O,void 0));get clanIcon(){return this.#m}set clanIcon(w){this.#m=w}#f=(B(this,M),B(this,A,void 0));get clanTag(){return this.#f}set clanTag(w){this.#f=w}#p=(B(this,x),B(this,Ze,!1));get highlight(){return this.#p}set highlight(w){this.#p=w}#v=(B(this,Ye),B(this,Xe,!1));get ephemeral(){return this.#v}set ephemeral(w){this.#v=w}#u=(B(this,Ge),B(this,Qe,new Date));get timestamp(){return this.#u}set timestamp(w){this.#u=w}#g=(B(this,et),B(this,it,!1));get twentyFour(){return this.#g}set twentyFour(w){this.#g=w}#_=(B(this,st),B(this,D,!1));get messageBodyOnly(){return this.#_}set messageBodyOnly(w){this.#_=w}#z=(B(this,u),B(this,Fe,!1));get lightTheme(){return this.#z}set lightTheme(w){this.#z=w}#b=(B(this,rt),B(this,V,!1));get compactMode(){return this.#b}set compactMode(w){this.#b=w}#y=(B(this,f),B(this,Lt,!1));get noBackground(){return this.#y}set noBackground(w){this.#y=w}#x=(B(this,Ht),B(this,Ft,!1));get hasThread(){return this.#x}set hasThread(w){this.#x=w}#M=(B(this,ls),B(this,ds,()=>{}));get dismissMessageClicked(){return this.#M}set dismissMessageClicked(w){this.#M=w}willUpdate(){this.hasThread=Array.from(this.children).some((w)=>w.tagName.toLowerCase()==="discord-thread"),this.highlight=this.highlight||Array.from(this.children).some((w)=>w.tagName.toLowerCase()==="discord-mention"&&w.hasAttribute("highlight")&&(w.type==="user"||w.type==="role"))}handleSpaceToDismissMessage(w){if(w.code==="Space")w.preventDefault(),w.stopPropagation(),this.dismissMessageClicked?.()}render(){let w={author:this.author,bot:this.bot,officialApp:this.officialApp,verified:this.verified,server:this.server,op:this.op,roleColor:this.roleColor,roleIcon:this.roleIcon,clanIcon:this.clanIcon,clanTag:this.clanTag,roleName:this.roleName},d=this.profile!==void 0&&Reflect.get(vt,this.profile)||{},C={...w,...d,avatar:this.resolveAvatar(d.avatar??this.avatar)},$t=Mt(this.timestamp,this.compactMode,this.twentyFour)??void 0;return n`
			<slot name="reply"></slot>
			<div
				class=${Le({"discord-message-inner":!0,"discord-message-inner-center":this.messageBodyOnly})}
			>
				${I(this.compactMode&&!this.messageBodyOnly,()=>n`<time datetime="${Z($t)}" class="discord-message-timestamp">${$t}</time>`,()=>null)}
				${I(this.messageBodyOnly,()=>n`<time
							datetime="${Z($t)}"
							class=${Le({"discord-message-timestamp":!0,"discord-message-timestamp-hover":!0,"discord-message-body-only-indent":!this.compactMode})}
						></time>`,()=>null)}
				${I(this.compactMode||this.messageBodyOnly,()=>null,()=>n`<div class="discord-author-avatar">
							<img src="${Z(C.avatar)}" alt="${Z(C.author)}" />
						</div>`)}

				<div class="discord-message-content">
					${I(this.compactMode||this.messageBodyOnly,()=>null,()=>n`
							<discord-author-info
								author=${C.author??""}
								?bot=${C.bot??!1}
								?server=${C.server??!1}
								?official-app=${C.officialApp??!1}
								?verified=${C.verified??!1}
								?op=${C.op??!1}
								role-color=${C.roleColor??""}
								role-icon=${C.roleIcon??""}
								role-name=${C.roleName??""}
								clan-icon=${C.clanIcon??""}
								clan-tag=${C.clanTag??""}
							></discord-author-info
							><time datetime="${Z($t)}" class="discord-message-timestamp">${$t}</time>
						`)}
					<div class="discord-message-body">
						${I(this.compactMode,()=>n`<discord-author-info
									author=${C.author??""}
									?bot=${C.bot??!1}
									?server=${C.server??!1}
									?official-app=${C.officialApp??!1}
									?verified=${C.verified??!1}
									?op=${C.op??!1}
									role-color=${C.roleColor??""}
									role-icon=${C.roleIcon??""}
									role-name=${C.roleName??""}
									clan-icon=${C.clanIcon??""}
									clan-tag=${C.clanTag??""}
								></discord-author-info>`,()=>null)}<span class="discord-message-markup"><slot></slot></span>
						${I(this.edited,()=>n`<span class="discord-message-edited">(edited)</span>`,()=>null)}
					</div>
					<div class="discord-message-compact-indent">
						<slot name="attachments"></slot>
						<slot name="embeds"></slot>
						<slot name="components"></slot>
						<slot name="reactions"></slot>
						<slot name="thread"></slot>
						${I(this.ephemeral,()=>n`
								<div class="discord-message-ephemeral">
									${ss()} Only you can see this •
									<span
										role="button"
										class="discord-message-ephemeral-link"
										@click=${this.dismissMessageClicked}
										@keydown=${this.handleSpaceToDismissMessage}
										>Dismiss message</span
									>
								</div>
							`,()=>null)}
					</div>
				</div>
			</div>
		`}resolveAvatar(w){return w===void 0?Pe.default:Pe[w]??w??Pe.default}constructor(){super(...arguments);B(this,ms)}static{B(t,s)}};return fs=t})();var wt=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},Re=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},C3=(()=>{let e=[ie("discord-custom-emoji")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[];var J=class extends a{static{t=this}static{let S=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p()],y=[p()],o=[p({attribute:!1})],b=[p({type:Boolean,attribute:"embed-emoji"})],z=[p({type:Boolean,attribute:"jumbo"})],wt(this,null,c,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(k)=>("name"in k),get:(k)=>k.name,set:(k,Y)=>{k.name=Y}},metadata:S},r,l),wt(this,null,y,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(k)=>("url"in k),get:(k)=>k.url,set:(k,Y)=>{k.url=Y}},metadata:S},_,h),wt(this,null,o,{kind:"accessor",name:"customEmojisMap",static:!1,private:!1,access:{has:(k)=>("customEmojisMap"in k),get:(k)=>k.customEmojisMap,set:(k,Y)=>{k.customEmojisMap=Y}},metadata:S},H,g),wt(this,null,b,{kind:"accessor",name:"embedEmoji",static:!1,private:!1,access:{has:(k)=>("embedEmoji"in k),get:(k)=>k.embedEmoji,set:(k,Y)=>{k.embedEmoji=Y}},metadata:S},v,m),wt(this,null,z,{kind:"accessor",name:"jumbo",static:!1,private:!1,access:{has:(k)=>("jumbo"in k),get:(k)=>k.jumbo,set:(k,Y)=>{k.jumbo=Y}},metadata:S},U,N),wt(null,i={value:t},e,{kind:"class",name:t.name,metadata:S},null,s),J=t=i.value,S)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:S})}static styles=te`
		.discord-custom-emoji {
			display: inline-block;
			cursor: pointer;
		}

		.discord-custom-emoji .discord-custom-emoji-image {
			object-fit: contain;
			width: 1.375rem;
			height: 1.375rem;
			vertical-align: bottom;
		}

		.discord-custom-emoji .discord-custom-jumbo-emoji-image {
			width: 3rem;
			height: 3rem;
			min-height: 3rem;
		}

		.discord-embed-custom-emoji {
			display: inline-block;
		}

		.discord-embed-custom-emoji .discord-embed-custom-emoji-image {
			width: 18px;
			height: 18px;
			vertical-align: bottom;
		}
	`;#e=Re(this,r,void 0);get name(){return this.#e}set name(S){this.#e=S}#t=(Re(this,l),Re(this,_,void 0));get url(){return this.#t}set url(S){this.#t=S}#i=(Re(this,h),Re(this,H,{}));get customEmojisMap(){return this.#i}set customEmojisMap(S){this.#i=S}#s=(Re(this,g),Re(this,v,void 0));get embedEmoji(){return this.#s}set embedEmoji(S){this.#s=S}#a=(Re(this,m),Re(this,U,void 0));get jumbo(){return this.#a}set jumbo(S){this.#a=S}willUpdate(){if(!this.url&&Boolean(this.name)){let S=yi(this.name)??this.customEmojisMap[this.name];if(S)this.url??=S.url??"",this.embedEmoji??=S.embedEmoji??!1}}render(){let S=`:${this.name}:`;return n`<span
			class=${Le({"discord-embed-custom-emoji":this.embedEmoji,"discord-custom-emoji":!this.embedEmoji})}
			><img
				aria-label=${S}
				src=${Z(this.url)}
				alt=${S}
				draggable="false"
				class=${Le({"discord-embed-custom-emoji-image":this.embedEmoji,"discord-custom-emoji-image":!this.embedEmoji,"discord-custom-jumbo-emoji-image":this.jumbo})}
		/></span> `}constructor(){super(...arguments);Re(this,N)}static{Re(t,s)}};return J=t})();var Ve=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},ae=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},R3=(()=>{let e=[ie("discord-embed")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[],Y,L=[],j=[],Q,le=[],ce=[],de,me=[],fe=[],pe,ve=[],ue=[],ge,_e=[],ze=[],be,ye=[],xe=[];var Me=class extends a{static{t=this}static{let O=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p()],y=[p({attribute:"author-name"})],o=[p({attribute:"author-image"})],b=[p({attribute:"author-url"})],z=[p({attribute:"embed-title"})],J=[p({attribute:!1})],Y=[p()],Q=[p()],de=[p()],pe=[p()],ge=[p()],be=[ne({context:Ee,subscribe:!0}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],Ve(this,null,c,{kind:"accessor",name:"color",static:!1,private:!1,access:{has:(M)=>("color"in M),get:(M)=>M.color,set:(M,W)=>{M.color=W}},metadata:O},r,l),Ve(this,null,y,{kind:"accessor",name:"authorName",static:!1,private:!1,access:{has:(M)=>("authorName"in M),get:(M)=>M.authorName,set:(M,W)=>{M.authorName=W}},metadata:O},_,h),Ve(this,null,o,{kind:"accessor",name:"authorImage",static:!1,private:!1,access:{has:(M)=>("authorImage"in M),get:(M)=>M.authorImage,set:(M,W)=>{M.authorImage=W}},metadata:O},H,g),Ve(this,null,b,{kind:"accessor",name:"authorUrl",static:!1,private:!1,access:{has:(M)=>("authorUrl"in M),get:(M)=>M.authorUrl,set:(M,W)=>{M.authorUrl=W}},metadata:O},v,m),Ve(this,null,z,{kind:"accessor",name:"embedTitle",static:!1,private:!1,access:{has:(M)=>("embedTitle"in M),get:(M)=>M.embedTitle,set:(M,W)=>{M.embedTitle=W}},metadata:O},U,N),Ve(this,null,J,{kind:"accessor",name:"embedEmojisMap",static:!1,private:!1,access:{has:(M)=>("embedEmojisMap"in M),get:(M)=>M.embedEmojisMap,set:(M,W)=>{M.embedEmojisMap=W}},metadata:O},S,k),Ve(this,null,Y,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(M)=>("url"in M),get:(M)=>M.url,set:(M,W)=>{M.url=W}},metadata:O},L,j),Ve(this,null,Q,{kind:"accessor",name:"thumbnail",static:!1,private:!1,access:{has:(M)=>("thumbnail"in M),get:(M)=>M.thumbnail,set:(M,W)=>{M.thumbnail=W}},metadata:O},le,ce),Ve(this,null,de,{kind:"accessor",name:"image",static:!1,private:!1,access:{has:(M)=>("image"in M),get:(M)=>M.image,set:(M,W)=>{M.image=W}},metadata:O},me,fe),Ve(this,null,pe,{kind:"accessor",name:"video",static:!1,private:!1,access:{has:(M)=>("video"in M),get:(M)=>M.video,set:(M,W)=>{M.video=W}},metadata:O},ve,ue),Ve(this,null,ge,{kind:"accessor",name:"provider",static:!1,private:!1,access:{has:(M)=>("provider"in M),get:(M)=>M.provider,set:(M,W)=>{M.provider=W}},metadata:O},_e,ze),Ve(this,null,be,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(M)=>("lightTheme"in M),get:(M)=>M.lightTheme,set:(M,W)=>{M.lightTheme=W}},metadata:O},ye,xe),Ve(null,i={value:t},e,{kind:"class",name:t.name,metadata:O},null,s),Me=t=i.value,O)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:O})}static styles=te`
		:host {
			color: #dcddde;
			display: flex;
			font-size: 13px;
			line-height: 150%;
			margin-bottom: 8px;
			margin-top: 8px;
		}

		:host([light-theme]) {
			color: #2e3338;
		}

		:host .discord-left-border {
			background-color: #202225;
			border-radius: 4px 0 0 4px;
			flex-shrink: 0;
			width: 4px;
		}

		:host([light-theme]) .discord-left-border {
			background-color: #e3e5e8;
		}

		:host .discord-embed-root {
			display: grid;
			grid-auto-flow: row;
			grid-row-gap: 0.25rem;
			min-height: 0;
			min-width: 0;
			text-indent: 0;
		}

		:host .discord-embed-wrapper {
			background-color: #2f3136;
			max-width: 520px;
			border: 1px solid rgba(46, 48, 54, 0.6);
			border-radius: 0 4px 4px 0;
			justify-self: start;
			align-self: start;
			display: grid;
			box-sizing: border-box;
		}

		:host([light-theme]) .discord-embed-wrapper {
			background-color: rgb(242, 243, 245);
			border-color: rgba(205, 205, 205, 0.3);
		}

		:host .discord-embed-wrapper .discord-embed-grid {
			display: inline-grid;
			grid-template-columns: auto -webkit-min-content;
			grid-template-columns: auto min-content;
			grid-template-columns: auto;
			grid-template-rows: auto;
			padding: 0.5rem 1rem 1rem 0.75rem;
		}

		:host .discord-embed-thumbnail {
			border-radius: 4px;
			flex-shrink: 0;
			grid-column: 2/2;
			grid-row: 1/8;
			justify-self: end;
			margin-left: 16px;
			margin-top: 8px;
			max-height: 80px;
			max-width: 80px;
			object-fit: contain;
			object-position: top center;
		}

		:host .discord-embed-author {
			-webkit-box-align: center;
			align-items: center;
			color: #fff;
			font-size: 14px;
			display: flex;
			font-weight: 600;
			grid-column: 1 / 1;
			margin-top: 8px;
			min-width: 0;
		}

		:host([light-theme]) .discord-embed-author {
			color: #060607;
		}

		:host .discord-embed-author a {
			color: #fff;
			font-weight: 600;
			text-decoration: none;
		}

		:host .discord-embed-author a:hover {
			text-decoration: underline;
		}

		:host([light-theme]) .discord-embed-author a {
			color: #060607;
		}

		:host .discord-embed-author .discord-author-image {
			border-radius: 50%;
			height: 24px;
			margin-right: 8px;
			width: 24px;
		}

		:host .discord-embed-author-block,
		:host .discord-embed-author-block > span {
			max-width: 95%;
		}

		:host .discord-embed-provider {
			font-size: 0.75rem;
			line-height: 1rem;
			font-weight: 400;
			grid-column: 1/1;
			margin-top: 8px;
			unicode-bidi: plaintext;
			text-align: left;
		}

		:host([light-theme]) .discord-embed-provider {
			color: #4f545c;
		}

		:host .discord-embed-title {
			-webkit-box-align: center;
			align-items: center;
			color: #fff;
			display: inline-block;
			font-size: 1rem;
			font-weight: 600;
			grid-column: 1 / 1;
			margin-top: 8px;
			min-width: 0;
		}

		:host([light-theme]) .discord-embed-title {
			color: #060607;
		}

		:host .discord-embed-title a {
			color: #00aff4;
			font-weight: 600;
			text-decoration: none;
		}

		:host .discord-embed-title a:hover {
			text-decoration: underline;
		}

		:host .discord-embed-image {
			border-radius: 4px;
			max-width: 300px;
			max-height: 300px;
		}

		:host .discord-embed-media {
			border-radius: 4px;
			contain: paint;
			display: block;
			grid-column: 1/1;
			margin-top: 16px;
		}

		:host .discord-embed-media.discord-embed-media-video {
			height: 225px;
		}

		:host .discord-embed.media .discord-embed-image {
			overflow: hidden;
			position: relative;
			user-select: text;
		}

		:host .discord-embed-media .discord-embed-video {
			-webkit-box-align: center;
			-webkit-box-pack: center;
			align-items: center;
			border-radius: 0;
			cursor: pointer;
			display: flex;
			height: 100%;
			justify-content: center;
			max-height: 100%;
			width: 100%;

			width: 400px;
			height: 225px;
			left: 0px;
			top: 0px;
		}

		.discord-embed-custom-emoji {
			display: inline-block;
		}

		.discord-embed-custom-emoji .discord-embed-custom-emoji-image {
			width: 18px;
			height: 18px;
			vertical-align: bottom;
		}

		slot[name='footer']::slotted(*) {
			grid-column: 1/3;
			grid-row: auto/auto;
		}
	`;#e=ae(this,r,void 0);get color(){return this.#e}set color(O){this.#e=O}#t=(ae(this,l),ae(this,_,void 0));get authorName(){return this.#t}set authorName(O){this.#t=O}#i=(ae(this,h),ae(this,H,void 0));get authorImage(){return this.#i}set authorImage(O){this.#i=O}#s=(ae(this,g),ae(this,v,void 0));get authorUrl(){return this.#s}set authorUrl(O){this.#s=O}#a=(ae(this,m),ae(this,U,void 0));get embedTitle(){return this.#a}set embedTitle(O){this.#a=O}#r=(ae(this,N),ae(this,S,{}));get embedEmojisMap(){return this.#r}set embedEmojisMap(O){this.#r=O}#o=(ae(this,k),ae(this,L,void 0));get url(){return this.#o}set url(O){this.#o=O}#n=(ae(this,j),ae(this,le,void 0));get thumbnail(){return this.#n}set thumbnail(O){this.#n=O}#h=(ae(this,ce),ae(this,me,void 0));get image(){return this.#h}set image(O){this.#h=O}#l=(ae(this,fe),ae(this,ve,void 0));get video(){return this.#l}set video(O){this.#l=O}#c=(ae(this,ue),ae(this,_e,void 0));get provider(){return this.#c}set provider(O){this.#c=O}#d=(ae(this,ze),ae(this,ye,!1));get lightTheme(){return this.#d}set lightTheme(O){this.#d=O}render(){let O=this.parseTitle(this.authorName),M=this.parseTitle(this.embedTitle);return n`<div style=${Be({"background-color":this.color})} class="discord-left-border"></div>
			<div class="discord-embed-root">
				<div class="discord-embed-wrapper">
					<div class="discord-embed-grid">
						${I(this.provider,()=>n`<div class="discord-embed-provider">${this.provider}</div>`)}
						${I(O,()=>n`<div class="discord-embed-author">
									${I(this.authorImage,()=>n`<img src=${Z(this.authorImage)} alt="" class="discord-author-image" />`)}
									${I(this.authorUrl,()=>n`<a
												href=${Z(this.authorUrl)}
												target="_blank"
												rel="noopener noreferrer"
												class="discord-embed-author-block"
											>
												<span class="discord-embed-author-block">${O}</span>
											</a>`,()=>n`<span class="discord-embed-author-block">${O}</span>`)}
								</div>`)}
						${I(M,()=>n`<div class="discord-embed-title">
									${this.url?n`<a href="${this.url}" target="_blank" rel="noopener noreferrer"> ${M} </a>`:n`${M}`}
								</div>`)}
						<slot name="description"></slot>
						<slot name="fields"></slot>
						${I(this.image||this.video,()=>n`<div class=${Le({"discord-embed-media":!0,"discord-embed-media-video":Boolean(this.video)})}>
									${this.renderMedia()}
								</div>`)}
						${I(this.thumbnail,()=>n`<img src=${Z(this.thumbnail)} alt="" class="discord-embed-thumbnail" />`)}
						<slot name="footer"></slot>
					</div>
				</div>
			</div>`}renderMedia(){if(this.video)return n`
				<video
					controls
					muted
					preload="none"
					poster=${Z(this.image)}
					src=${Z(this.video)}
					height="225"
					width="400"
					class="discord-embed-video"
				>
					<img src=${Z(this.image)} alt="Discord embed media" class="discord-embed-image" />
				</video>
			`;if(this.image)return n`<img src=${Z(this.image)} alt="Discord embed media" class="discord-embed-image" />`;return null}parseTitle(O){if(!O)return null;let M=[],W="";for(let A of O.split(`
`)){for(let x of A.split(" ")){let q=yi(x)??this.embedEmojisMap[x]??{};if(q.name)M.push(n`<discord-custom-emoji name=${q.name} url=${Z(q.url)} embed-emoji></discord-custom-emoji>`);else W+=`${x} `;if(W===" ")M.push(n`<br />`)}M.push(W),W=""}return M.map((A)=>{if(typeof A==="string")return n`<span>${A}</span>`;return A})}constructor(){super(...arguments);ae(this,xe)}static{ae(t,s)}};return Me=t})();var vr=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},ur=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},q3=(()=>{let e=[ie("discord-embed-description")],i,s=[],t,a=G;var c=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(vr(null,i={value:t},e,{kind:"class",name:t.name,metadata:r},null,s),c=t=i.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=te`
		:host {
			font-size: 0.875rem;
			font-weight: 400;
			grid-column: 1/1;
			line-height: 1.125rem;
			margin-top: 8px;
			min-width: 0;
		}
	`;render(){return n`<slot></slot>`}static{ur(t,s)}};return c=t})();var Bt=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},qe=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},i8=(()=>{let e=[ie("discord-embed-footer")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[];var z=class extends a{static{t=this}static{let U=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p({attribute:"footer-image"})],y=[p({attribute:"footer-image-alt"})],o=[p({type:String,reflect:!0,converter:(N)=>Mt(N),attribute:!0})],b=[ne({context:Ee,subscribe:!0}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],Bt(this,null,c,{kind:"accessor",name:"footerImage",static:!1,private:!1,access:{has:(N)=>("footerImage"in N),get:(N)=>N.footerImage,set:(N,J)=>{N.footerImage=J}},metadata:U},r,l),Bt(this,null,y,{kind:"accessor",name:"footerImageAlt",static:!1,private:!1,access:{has:(N)=>("footerImageAlt"in N),get:(N)=>N.footerImageAlt,set:(N,J)=>{N.footerImageAlt=J}},metadata:U},_,h),Bt(this,null,o,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(N)=>("timestamp"in N),get:(N)=>N.timestamp,set:(N,J)=>{N.timestamp=J}},metadata:U},H,g),Bt(this,null,b,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(N)=>("lightTheme"in N),get:(N)=>N.lightTheme,set:(N,J)=>{N.lightTheme=J}},metadata:U},v,m),Bt(null,i={value:t},e,{kind:"class",name:t.name,metadata:U},null,s),z=t=i.value,U)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:U})}static styles=te`
		:host {
			-webkit-box-align: center;
			align-items: center;
			display: flex;
			font-size: 12px;
			line-height: 16px;
			font-weight: 500;
			margin-top: 8px;
		}

		:host([light-theme]) {
			color: #747f8d;
		}

		:host .discord-footer-image {
			border-radius: 50%;
			flex-shrink: 0;
			height: 20px;
			margin-right: 8px;
			width: 20px;
		}

		:host .discord-footer-separator {
			color: #dcddde;
			font-weight: 500;
			display: inline-block;
			margin: 0 4px;
		}

		:host([light-theme]) .discord-footer-separator {
			color: #5c5e66;
		}
	`;#e=qe(this,r,void 0);get footerImage(){return this.#e}set footerImage(U){this.#e=U}#t=(qe(this,l),qe(this,_,void 0));get footerImageAlt(){return this.#t}set footerImageAlt(U){this.#t=U}#i=(qe(this,h),qe(this,H,void 0));get timestamp(){return this.#i}set timestamp(U){this.#i=U}#s=(qe(this,g),qe(this,v,!1));get lightTheme(){return this.#s}set lightTheme(U){this.#s=U}updateTimestamp(U){if(U&&!Number.isNaN(new Date(U).getTime()))this.timestamp=Mt(U)}render(){return this.updateTimestamp(this.timestamp),n`${I(this.footerImage,()=>n`<img src=${Z(this.footerImage)} alt=${Z(this.footerImageAlt)} class="discord-footer-image" />`)}
			<slot></slot>
			${I(this.timestamp,()=>n`<span class="discord-footer-separator">&bull;</span>`)}
			${I(this.timestamp,()=>` ${this.timestamp}`,()=>null)}`}constructor(){super(...arguments);qe(this,m)}static{qe(t,s)}};return z=t})();var gr=T`
	<path
		fill="currentColor"
		d="M56 50.6667V13.3333C56 10.4 53.6 8 50.6667 8H13.3333C10.4 8 8 10.4 8 13.3333V50.6667C8 53.6 10.4 56 13.3333 56H50.6667C53.6 56 56 53.6 56 50.6667ZM22.6667 36L29.3333 44.0267L38.6667 32L50.6667 48H13.3333L22.6667 36Z"
	/>
`;function Rt(e={}){return n`<svg ${E(e)} aria-hidden="false" width="64" height="64" viewBox="0 0 64 64">${gr}</svg>`}var _r=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M5 3C3.89543 3 3 3.89543 3 5V19C3 20.1046 3.89543 21 5 21H19C20.1046 21 21 20.1046 21 19V5C21 3.89543 20.1046 3 19 3H5ZM16.8995 8.41419L15.4853 6.99998L7 15.4853L8.41421 16.8995L16.8995 8.41419Z"
	/>
`;function Ut(e){return n`<svg ${E(e||{})} class="discord-command-icon" aria-hidden="false" width="24" height="24" viewBox="0 0 24 24">
		${_r}
	</svg>`}var zr=T`
	<path
		d="M0.809739 3.59646L5.12565 0.468433C5.17446 0.431163 5.23323 0.408043 5.2951 0.401763C5.35698 0.395482 5.41943 0.406298 5.4752 0.432954C5.53096 0.45961 5.57776 0.50101 5.61013 0.552343C5.64251 0.603676 5.65914 0.662833 5.6581 0.722939V2.3707C10.3624 2.3707 11.2539 5.52482 11.3991 7.21174C11.4028 7.27916 11.3848 7.34603 11.3474 7.40312C11.3101 7.46021 11.2554 7.50471 11.1908 7.53049C11.1262 7.55626 11.0549 7.56204 10.9868 7.54703C10.9187 7.53201 10.857 7.49695 10.8104 7.44666C8.72224 5.08977 5.6581 5.63359 5.6581 5.63359V7.28135C5.65831 7.34051 5.64141 7.39856 5.60931 7.44894C5.5772 7.49932 5.53117 7.54004 5.4764 7.5665C5.42163 7.59296 5.3603 7.60411 5.29932 7.59869C5.23834 7.59328 5.18014 7.57151 5.13128 7.53585L0.809739 4.40892C0.744492 4.3616 0.691538 4.30026 0.655067 4.22975C0.618596 4.15925 0.599609 4.08151 0.599609 4.00269C0.599609 3.92386 0.618596 3.84612 0.655067 3.77562C0.691538 3.70511 0.744492 3.64377 0.809739 3.59646Z"
		fill="currentColor"
	/>
`;function as(e={}){return n`<svg ${E(e)} class="discord-reply-icon" aria-hidden="false" width="12" height="8" viewBox="0 0 12 8">${zr}</svg>`}var he=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},K=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},Ks=(()=>{let e=[ie("discord-reply")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[],Y,L=[],j=[],Q,le=[],ce=[],de,me=[],fe=[],pe,ve=[],ue=[],ge,_e=[],ze=[],be,ye=[],xe=[],Me,O=[],M=[],W,A=[],x=[],q,Ze=[],Ye=[],Ke,Xe=[],Ge=[],Je,Qe=[],et=[],tt,it=[],st=[];var at=class extends a{static{t=this}static{let D=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p()],y=[p()],o=[p()],b=[p({type:Boolean})],z=[p({type:Boolean})],J=[p({type:Boolean,attribute:"official-app"})],Y=[p({type:Boolean})],Q=[p({type:Boolean})],de=[p({type:Boolean})],pe=[p({attribute:"role-color"})],ge=[p({type:Boolean})],be=[p({type:Boolean})],Me=[p({type:Boolean})],W=[p({attribute:"clan-icon"})],q=[p({attribute:"clan-tag"})],Ke=[p({type:Boolean,reflect:!0})],Je=[ne({context:Ee}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],tt=[ne({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],he(this,null,c,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(u)=>("profile"in u),get:(u)=>u.profile,set:(u,P)=>{u.profile=P}},metadata:D},r,l),he(this,null,y,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(u)=>("author"in u),get:(u)=>u.author,set:(u,P)=>{u.author=P}},metadata:D},_,h),he(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(u)=>("avatar"in u),get:(u)=>u.avatar,set:(u,P)=>{u.avatar=P}},metadata:D},H,g),he(this,null,b,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(u)=>("bot"in u),get:(u)=>u.bot,set:(u,P)=>{u.bot=P}},metadata:D},v,m),he(this,null,z,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(u)=>("server"in u),get:(u)=>u.server,set:(u,P)=>{u.server=P}},metadata:D},U,N),he(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(u)=>("officialApp"in u),get:(u)=>u.officialApp,set:(u,P)=>{u.officialApp=P}},metadata:D},S,k),he(this,null,Y,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(u)=>("op"in u),get:(u)=>u.op,set:(u,P)=>{u.op=P}},metadata:D},L,j),he(this,null,Q,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(u)=>("verified"in u),get:(u)=>u.verified,set:(u,P)=>{u.verified=P}},metadata:D},le,ce),he(this,null,de,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(u)=>("edited"in u),get:(u)=>u.edited,set:(u,P)=>{u.edited=P}},metadata:D},me,fe),he(this,null,pe,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(u)=>("roleColor"in u),get:(u)=>u.roleColor,set:(u,P)=>{u.roleColor=P}},metadata:D},ve,ue),he(this,null,ge,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(u)=>("command"in u),get:(u)=>u.command,set:(u,P)=>{u.command=P}},metadata:D},_e,ze),he(this,null,be,{kind:"accessor",name:"attachment",static:!1,private:!1,access:{has:(u)=>("attachment"in u),get:(u)=>u.attachment,set:(u,P)=>{u.attachment=P}},metadata:D},ye,xe),he(this,null,Me,{kind:"accessor",name:"mentions",static:!1,private:!1,access:{has:(u)=>("mentions"in u),get:(u)=>u.mentions,set:(u,P)=>{u.mentions=P}},metadata:D},O,M),he(this,null,W,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(u)=>("clanIcon"in u),get:(u)=>u.clanIcon,set:(u,P)=>{u.clanIcon=P}},metadata:D},A,x),he(this,null,q,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(u)=>("clanTag"in u),get:(u)=>u.clanTag,set:(u,P)=>{u.clanTag=P}},metadata:D},Ze,Ye),he(this,null,Ke,{kind:"accessor",name:"deleted",static:!1,private:!1,access:{has:(u)=>("deleted"in u),get:(u)=>u.deleted,set:(u,P)=>{u.deleted=P}},metadata:D},Xe,Ge),he(this,null,Je,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(u)=>("lightTheme"in u),get:(u)=>u.lightTheme,set:(u,P)=>{u.lightTheme=P}},metadata:D},Qe,et),he(this,null,tt,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(u)=>("compactMode"in u),get:(u)=>u.compactMode,set:(u,P)=>{u.compactMode=P}},metadata:D},it,st),he(null,i={value:t},e,{kind:"class",name:t.name,metadata:D},null,s),at=t=i.value,D)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:D})}static styles=te`
		:host {
			color: #b9bbbe;
			display: flex;
			font-size: 0.875rem;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;

			padding-top: 2px;
			margin-left: 56px;
			margin-bottom: 4px;
			align-items: center;
			line-height: 1.125rem;
			position: relative;
			white-space: pre;
			user-select: none;
		}

		:host([light-theme]) {
			color: #4f5660;
		}

		:host([compact-mode]),
		:host([deleted]) {
			margin-left: 62px;
			margin-bottom: 0;
		}

		:host:before {
			content: '';
			display: block;
			position: absolute;
			top: 50%;
			right: 100%;
			bottom: 0;
			left: -36px;
			margin-right: 4px;
			margin-top: -1px;
			margin-left: -1px;
			margin-bottom: -2px;
			border-left: 2px solid #4f545c !important;
			border-bottom: 0 solid #4f545c !important;
			border-right: 0 solid #4f545c !important;
			border-top: 2px solid #4f545c !important;
			border-top-left-radius: 6px;
		}

		:host([light-theme]):before {
			border-color: #747f8d !important;
		}

		.discord-replied-message-avatar,
		.discord-reply-badge {
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			width: 16px;
			height: 16px;
			border-radius: 50%;
			user-select: none;
			margin-right: 0.25rem;
		}

		.discord-reply-badge {
			display: flex;
			align-items: center;
			justify-content: center;
			color: #b9bbbe;
			background: #202225;
		}

		:host([light-theme]) .discord-reply-badge {
			color: #4f5660;
			background: #e3e5e8;
		}

		:host .discord-clan-tag {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.8);
			color: #fff;
			font-size: 12px;
			font-weight: 500;
			margin-right: 0.25rem;
			border-radius: 4px;
			line-height: 100%;
			text-transform: uppercase;
			justify-content: space-between;
			display: inline-flex;
			align-items: center;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			height: 1.2rem;
			opacity: 0.55;
			transition: background-color 100ms ease-in-out;
			cursor: pointer;
		}

		:host .discord-clan-tag:hover {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.5);
		}

		:host([light-theme]) .discord-clan-tag {
			opacity: 0.65;
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.09);
			color: #000;
		}

		:host([light-theme]) .discord-clan-tag:hover {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host .discord-clan-tag svg,
		:host .discord-clan-tag img {
			display: inline-flex;
			align-items: center;
			margin-right: 0.25rem;
			right: 0.25rem;
		}

		:host .discord-clan-tag span {
			display: inline-flex;
			align-items: center;
			user-select: none;
			-webkit-user-select: none;
			line-height: 1rem !important;
		}

		.discord-application-tag {
			background-color: hsl(235, 85.6%, 64.7%);
			color: #fff;
			font-size: 0.625rem;
			margin-right: 0.25rem;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host([compact-mode]) .discord-application-tag {
			margin-right: 0.25rem;
		}

		.discord-application-tag .discord-application-tag-verified {
			width: 0.9375rem;
			height: 0.9375rem;
			margin-left: -0.1rem;
		}

		.discord-application-tag.discord-application-tag-op {
			background-color: #c9cdfb;
			color: #4752c4;
			border-radius: 0.4rem;
		}

		.discord-replied-message-username {
			flex-shrink: 0;
			font-size: inherit;
			line-height: inherit;
			margin-right: 0.25rem;
			opacity: 0.64;
			font-weight: 500;
			color: #fff;
		}

		.discord-replied-message-username:hover {
			text-decoration: underline;
			cursor: pointer;
		}

		.discord-replied-message-content {
			color: inherit;
			font-size: inherit;
			line-height: inherit;
			white-space: pre;
			text-overflow: ellipsis;
			user-select: none;
			cursor: pointer;
		}

		.discord-replied-deleted-message-content {
			color: inherit;
			font-size: inherit;
			line-height: inherit;
			white-space: pre;
			text-overflow: ellipsis;
		}

		.discord-message-edited {
			color: #72767d;
			font-size: 10px;
		}

		:host([light-theme]) .discord-message-edited {
			color: #99aab5;
		}

		.discord-replied-message-content:hover {
			color: #fff;
		}

		:host([light-theme]) .discord-replied-message-content:hover {
			color: #000;
		}

		:host .discord-replied-message-content .discord-message-edited {
			margin-left: 0.25rem;
		}

		.discord-replied-message-content-icon {
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			width: 20px;
			height: 20px;
			margin-left: 4px;
		}
	`;#e=K(this,r,void 0);get profile(){return this.#e}set profile(D){this.#e=D}#t=(K(this,l),K(this,_,"User"));get author(){return this.#t}set author(D){this.#t=D}#i=(K(this,h),K(this,H,void 0));get avatar(){return this.#i}set avatar(D){this.#i=D}#s=(K(this,g),K(this,v,!1));get bot(){return this.#s}set bot(D){this.#s=D}#a=(K(this,m),K(this,U,!1));get server(){return this.#a}set server(D){this.#a=D}#r=(K(this,N),K(this,S,!1));get officialApp(){return this.#r}set officialApp(D){this.#r=D}#o=(K(this,k),K(this,L,!1));get op(){return this.#o}set op(D){this.#o=D}#n=(K(this,j),K(this,le,!1));get verified(){return this.#n}set verified(D){this.#n=D}#h=(K(this,ce),K(this,me,!1));get edited(){return this.#h}set edited(D){this.#h=D}#l=(K(this,fe),K(this,ve,void 0));get roleColor(){return this.#l}set roleColor(D){this.#l=D}#c=(K(this,ue),K(this,_e,!1));get command(){return this.#c}set command(D){this.#c=D}#d=(K(this,ze),K(this,ye,!1));get attachment(){return this.#d}set attachment(D){this.#d=D}#m=(K(this,xe),K(this,O,!1));get mentions(){return this.#m}set mentions(D){this.#m=D}#f=(K(this,M),K(this,A,void 0));get clanIcon(){return this.#f}set clanIcon(D){this.#f=D}#p=(K(this,x),K(this,Ze,void 0));get clanTag(){return this.#p}set clanTag(D){this.#p=D}#v=(K(this,Ye),K(this,Xe,!1));get deleted(){return this.#v}set deleted(D){this.#v=D}#u=(K(this,Ge),K(this,Qe,!1));get lightTheme(){return this.#u}set lightTheme(D){this.#u=D}#g=(K(this,et),K(this,it,!1));get compactMode(){return this.#g}set compactMode(D){this.#g=D}resolveAvatar(D){return Pe[D]??D??Pe.default}render(){let D={author:this.author,bot:this.bot,verified:this.verified,officialApp:this.officialApp,op:this.op,server:this.server,roleColor:this.roleColor,clanIcon:this.clanIcon,clanTag:this.clanTag},u=Reflect.get(vt,this.profile)??{},P={...D,...u,avatar:this.resolveAvatar(u.avatar??this.avatar)},Fe=xi(P.clanIcon),rt=P.clanTag?.slice(0,4),nt=n`
			${I(P.bot&&!P.server&&!P.officialApp,()=>n`<span class="discord-application-tag">${P.verified?Ne():""}App</span>`)}
			${I(P.server&&!P.bot&&!P.officialApp,()=>n`<span class="discord-application-tag">Server</span>`)}
			${I(P.officialApp&&!P.server&&!P.bot,()=>n`<span class="discord-application-tag">${Ne()}OFFICIAL</span>`)}
		`;return n`${I(this.compactMode||this.deleted,()=>n`<div class="discord-reply-badge">${as()}</div>`,()=>n`<img class="discord-replied-message-avatar" src="${Z(P.avatar)}" alt="${Z(P.author)}" />`)}
		${I(this.deleted,()=>n`<div class="discord-replied-deleted-message-content"><em>Original message was deleted</em></div>`,()=>n`${nt}
					<span class="discord-replied-message-username" style=${Be({color:P.roleColor})}
						>${I(this.mentions,()=>"@")}${P.author}</span
					>
					${I(P.clanIcon&&P.clanTag&&P.clanTag?.length>0,()=>n`<span class="discord-clan-tag">
								${Fe==="string"?n`<img
											srcset=${Z(Fe)}
											alt=${Z(rt)}
											width="12"
											height="12"
											draggable="false"
										/>`:Fe}
								<span>${rt}</span>
							</span>`)}
					<!-- display: inline -->
					<div class="discord-replied-message-content"
						><slot></slot>${I(this.edited,()=>n`<span class="discord-message-edited">(edited)</span>`)}</div
					>
					${I(this.command,()=>Ut({class:"discord-replied-message-content-icon"}),()=>I(this.attachment,()=>Rt({class:"discord-replied-message-content-icon"})))}`)}`}constructor(){super(...arguments);K(this,st)}static{K(t,s)}};return at=t})();var br=T`
	<path d="M4.61241 0L6 0.845294L1.38759 10L0 9.15471L4.61241 0Z" fill="currentColor" />
`;function rs(e={}){return n`<svg ${E(e)} class="discord-command-icon" aria-hidden="false" width="6" height="10" viewBox="0 0 6 10" fill="none">
		${br}
	</svg>`}var yr=T`
	<path fill="currentColor" d="M2.06 7.61c-.25.95.31 1.92 1.26 2.18l4.3 1.15c.94.25 1.91-.31 2.17-1.26l1.15-4.3c.25-.94-.31-1.91-1.26-2.17l-4.3-1.15c-.94-.25-1.91.31-2.17 1.26l-1.15 4.3ZM12.98 7.87a2 2 0 0 0 1.75 2.95H20a2 2 0 0 0 1.76-2.95l-2.63-4.83a2 2 0 0 0-3.51 0l-2.63 4.83ZM5.86 13.27a.89.89 0 0 1 1.28 0l.75.77a.9.9 0 0 0 .54.26l1.06.12c.5.06.85.52.8 1.02l-.13 1.08c-.02.2.03.42.14.6l.56.92c.27.43.14 1-.28 1.26l-.9.58a.92.92 0 0 0-.37.48l-.36 1.02a.9.9 0 0 1-1.15.57l-1-.36a.89.89 0 0 0-.6 0l-1 .36a.9.9 0 0 1-1.15-.57l-.36-1.02a.92.92 0 0 0-.37-.48l-.9-.58a.93.93 0 0 1-.28-1.26l.56-.93c.11-.17.16-.38.14-.59l-.12-1.08c-.06-.5.3-.96.8-1.02l1.05-.12a.9.9 0 0 0 .54-.26l.75-.77ZM18.52 13.71a1.1 1.1 0 0 0-2.04 0l-.46 1.24c-.19.5-.57.88-1.07 1.07l-1.24.46a1.1 1.1 0 0 0 0 2.04l1.24.46c.5.19.88.57 1.07 1.07l.46 1.24c.35.95 1.7.95 2.04 0l.46-1.24c.19-.5.57-.88 1.07-1.07l1.24-.46a1.1 1.1 0 0 0 0-2.04l-1.24-.46a1.8 1.8 0 0 1-1.07-1.07l-.46-1.24Z">
	</path>
`;function os(e={}){return n`<svg ${E(e)} class="discord-command-icon-name" aria-hidden="false" width="10" height="10" viewBox="0 0 24 24" fill="none">
		${yr}
	</svg>`}var xr=T`
	<path fill="currentColor" d="M5.3 9.3a1 1 0 0 1 1.4 0l5.3 5.29 5.3-5.3a1 1 0 1 1 1.4 1.42l-6 6a1 1 0 0 1-1.4 0l-6-6a1 1 0 0 1 0-1.42Z"></path>
`;function Mi(e={}){return n`<svg ${E(e)} aria-hidden="false" width="18" height="18" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
		${xr}
	</svg>`}var Mr=T`
	<path fill="color-mix( in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%" d="M12 22a10 10 0 1 0-8.45-4.64c.13.19.11.44-.04.61l-2.06 2.37A1 1 0 0 0 2.2 22H12Z" class="">
    </path>
`;function ns(e={}){return n`<svg ${E(e)} aria-hidden="false" width="16" height="16" viewBox="0 0 24 24" fill="none">${Mr}</svg>`}var oe=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},F=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},sc=(()=>{let e=[ie("discord-command")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[],Y,L=[],j=[],Q,le=[],ce=[],de,me=[],fe=[],pe,ve=[],ue=[],ge,_e=[],ze=[],be,ye=[],xe=[],Me,O=[],M=[],W,A=[],x=[],q,Ze=[],Ye=[],Ke,Xe=[],Ge=[],Je,Qe=[],et=[],tt,it=[],st=[],at,D=[],u=[],P,Fe=[],rt=[];var nt=class extends a{static{t=this}static{let V=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p({attribute:"profile"})],y=[p({attribute:"author"})],o=[p({attribute:"avatar"})],b=[p({attribute:"role-color"})],z=[p({attribute:"command"})],J=[p({attribute:"type"})],Y=[p({attribute:"context-user-profile"})],Q=[p({attribute:"context-user-name"})],de=[p({attribute:"context-user-image"})],pe=[p({attribute:"context-user-role-color"})],ge=[p({type:Boolean,attribute:"context-user-bot"})],be=[p({type:Boolean,attribute:"context-user-bot-verified"})],Me=[p({type:Boolean,attribute:"context-command-reply"})],W=[p({type:Boolean,attribute:"context-attachment-reply"})],q=[p({type:String,attribute:"context-message-reply"})],Ke=[p({type:Boolean,attribute:"context-message-deleted"})],Je=[p({type:Boolean,attribute:"context-user-application-official"})],tt=[p({type:Boolean,attribute:"context-user-server"})],at=[ne({context:je}),p({type:Boolean,reflect:!0,attribute:"compact-mode"})],P=[ne({context:Ee}),p({type:Boolean,reflect:!0,attribute:"light-theme"})],oe(this,null,c,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(f)=>("profile"in f),get:(f)=>f.profile,set:(f,R)=>{f.profile=R}},metadata:V},r,l),oe(this,null,y,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(f)=>("author"in f),get:(f)=>f.author,set:(f,R)=>{f.author=R}},metadata:V},_,h),oe(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(f)=>("avatar"in f),get:(f)=>f.avatar,set:(f,R)=>{f.avatar=R}},metadata:V},H,g),oe(this,null,b,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(f)=>("roleColor"in f),get:(f)=>f.roleColor,set:(f,R)=>{f.roleColor=R}},metadata:V},v,m),oe(this,null,z,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(f)=>("command"in f),get:(f)=>f.command,set:(f,R)=>{f.command=R}},metadata:V},U,N),oe(this,null,J,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(f)=>("type"in f),get:(f)=>f.type,set:(f,R)=>{f.type=R}},metadata:V},S,k),oe(this,null,Y,{kind:"accessor",name:"contextUserProfile",static:!1,private:!1,access:{has:(f)=>("contextUserProfile"in f),get:(f)=>f.contextUserProfile,set:(f,R)=>{f.contextUserProfile=R}},metadata:V},L,j),oe(this,null,Q,{kind:"accessor",name:"contextUserName",static:!1,private:!1,access:{has:(f)=>("contextUserName"in f),get:(f)=>f.contextUserName,set:(f,R)=>{f.contextUserName=R}},metadata:V},le,ce),oe(this,null,de,{kind:"accessor",name:"contextUserAvatar",static:!1,private:!1,access:{has:(f)=>("contextUserAvatar"in f),get:(f)=>f.contextUserAvatar,set:(f,R)=>{f.contextUserAvatar=R}},metadata:V},me,fe),oe(this,null,pe,{kind:"accessor",name:"contextUserRoleColor",static:!1,private:!1,access:{has:(f)=>("contextUserRoleColor"in f),get:(f)=>f.contextUserRoleColor,set:(f,R)=>{f.contextUserRoleColor=R}},metadata:V},ve,ue),oe(this,null,ge,{kind:"accessor",name:"contextUserBot",static:!1,private:!1,access:{has:(f)=>("contextUserBot"in f),get:(f)=>f.contextUserBot,set:(f,R)=>{f.contextUserBot=R}},metadata:V},_e,ze),oe(this,null,be,{kind:"accessor",name:"contextUserBotVerified",static:!1,private:!1,access:{has:(f)=>("contextUserBotVerified"in f),get:(f)=>f.contextUserBotVerified,set:(f,R)=>{f.contextUserBotVerified=R}},metadata:V},ye,xe),oe(this,null,Me,{kind:"accessor",name:"contextCommandReply",static:!1,private:!1,access:{has:(f)=>("contextCommandReply"in f),get:(f)=>f.contextCommandReply,set:(f,R)=>{f.contextCommandReply=R}},metadata:V},O,M),oe(this,null,W,{kind:"accessor",name:"contextAttachmentReply",static:!1,private:!1,access:{has:(f)=>("contextAttachmentReply"in f),get:(f)=>f.contextAttachmentReply,set:(f,R)=>{f.contextAttachmentReply=R}},metadata:V},A,x),oe(this,null,q,{kind:"accessor",name:"contextMessageReply",static:!1,private:!1,access:{has:(f)=>("contextMessageReply"in f),get:(f)=>f.contextMessageReply,set:(f,R)=>{f.contextMessageReply=R}},metadata:V},Ze,Ye),oe(this,null,Ke,{kind:"accessor",name:"contextMessageDeleted",static:!1,private:!1,access:{has:(f)=>("contextMessageDeleted"in f),get:(f)=>f.contextMessageDeleted,set:(f,R)=>{f.contextMessageDeleted=R}},metadata:V},Xe,Ge),oe(this,null,Je,{kind:"accessor",name:"contextUserOfficialApplication",static:!1,private:!1,access:{has:(f)=>("contextUserOfficialApplication"in f),get:(f)=>f.contextUserOfficialApplication,set:(f,R)=>{f.contextUserOfficialApplication=R}},metadata:V},Qe,et),oe(this,null,tt,{kind:"accessor",name:"contextUserServer",static:!1,private:!1,access:{has:(f)=>("contextUserServer"in f),get:(f)=>f.contextUserServer,set:(f,R)=>{f.contextUserServer=R}},metadata:V},it,st),oe(this,null,at,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(f)=>("compactMode"in f),get:(f)=>f.compactMode,set:(f,R)=>{f.compactMode=R}},metadata:V},D,u),oe(this,null,P,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(f)=>("lightTheme"in f),get:(f)=>f.lightTheme,set:(f,R)=>{f.lightTheme=R}},metadata:V},Fe,rt),oe(null,i={value:t},e,{kind:"class",name:t.name,metadata:V},null,s),nt=t=i.value,V)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:V})}static styles=[Ks.styles,te`
			:host .discord-slash-command-name {
				color: color-mix(in oklab, hsl(200 calc(1 * 100%) 49.4% / 1) 100%, black 0%) !important;
				font-weight: 500;
				background-color: #3c4270;
				border-radius: 3px;
				display: flex;
				padding: 0 5px;
				align-items: center;
				gap: 2px;
				cursor: default;
			}

			:host .discord-slash-command-name:hover {
				color: #fffffd !important;
				background-color: #5865f2;
			}

			.discord-context-command-name {
				color: color-mix(in oklab, hsl(200 calc(1 * 100%) 49.4% / 1) 100%, black 0%) !important;
				opacity: 0.64;
				cursor: default;
				font-weight: 500;
			}

			.discord-arrow-right-icon {
				transform: rotate(267deg);
				width: 12px;
				height: 12px;
				fill: none;
				margin-right: 2px;
				margin-left: 2px;
				margin-top: 3px;
			}

			.discord-context-user {
				display: flex;
				align-items: center;
				margin-top: 3px;
			}

			.discord-message-margintop {
				margin-top: 3px;
			}

			:host .discord-message-deleted {
				color: rgb(185, 187, 190) !important;
				cursor: default;
			}

			:host .discord-replied-message-username {
				margin-right: 0;
			}

			:host([light-theme]) .discord-replied-message-username {
				color: rgb(46, 51, 56);
			}

			:host([compact-mode]) .discord-context-user {
				display: flex;
				align-items: center;
				margin: 0 !important;
			}

			:host([compact-mode]) .discord-message-margintop {
				margin-top: 0 !important;
			}
		`];#e=F(this,r,void 0);get profile(){return this.#e}set profile(V){this.#e=V}#t=(F(this,l),F(this,_,"User"));get author(){return this.#t}set author(V){this.#t=V}#i=(F(this,h),F(this,H,void 0));get avatar(){return this.#i}set avatar(V){this.#i=V}#s=(F(this,g),F(this,v,void 0));get roleColor(){return this.#s}set roleColor(V){this.#s=V}#a=(F(this,m),F(this,U,void 0));get command(){return this.#a}set command(V){this.#a=V}#r=(F(this,N),F(this,S,"slash_command"));get type(){return this.#r}set type(V){this.#r=V}#o=(F(this,k),F(this,L,void 0));get contextUserProfile(){return this.#o}set contextUserProfile(V){this.#o=V}#n=(F(this,j),F(this,le,"User"));get contextUserName(){return this.#n}set contextUserName(V){this.#n=V}#h=(F(this,ce),F(this,me,void 0));get contextUserAvatar(){return this.#h}set contextUserAvatar(V){this.#h=V}#l=(F(this,fe),F(this,ve,void 0));get contextUserRoleColor(){return this.#l}set contextUserRoleColor(V){this.#l=V}#c=(F(this,ue),F(this,_e,!1));get contextUserBot(){return this.#c}set contextUserBot(V){this.#c=V}#d=(F(this,ze),F(this,ye,!1));get contextUserBotVerified(){return this.#d}set contextUserBotVerified(V){this.#d=V}#m=(F(this,xe),F(this,O,!1));get contextCommandReply(){return this.#m}set contextCommandReply(V){this.#m=V}#f=(F(this,M),F(this,A,!1));get contextAttachmentReply(){return this.#f}set contextAttachmentReply(V){this.#f=V}#p=(F(this,x),F(this,Ze,void 0));get contextMessageReply(){return this.#p}set contextMessageReply(V){this.#p=V}#v=(F(this,Ye),F(this,Xe,!1));get contextMessageDeleted(){return this.#v}set contextMessageDeleted(V){this.#v=V}#u=(F(this,Ge),F(this,Qe,!1));get contextUserOfficialApplication(){return this.#u}set contextUserOfficialApplication(V){this.#u=V}#g=(F(this,et),F(this,it,!1));get contextUserServer(){return this.#g}set contextUserServer(V){this.#g=V}#_=(F(this,st),F(this,D,!1));get compactMode(){return this.#_}set compactMode(V){this.#_=V}#z=(F(this,u),F(this,Fe,!1));get lightTheme(){return this.#z}set lightTheme(V){this.#z=V}validCommandTypes=(F(this,rt),new Set(["user_command","message_command","slash_command"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordCommand `type` prop must be a string.");else if(!this.validCommandTypes.has(this.type))throw RangeError("DiscordCommand `type` prop must be one of: 'uer_command', 'message_command' or 'slash_command'")}}resolveAvatar(V){return Pe[V]??V??Pe.default}render(){this.checkType();let V={author:this.author,bot:!1,verified:!1,server:!1,roleColor:this.roleColor},f=Reflect.get(vt,this.profile)??{},R={...V,...f,avatar:this.resolveAvatar(f.avatar??this.avatar)},Lt={author:this.contextUserName,bot:this.contextUserBot,verified:this.contextUserBotVerified,server:!1,roleColor:this.contextUserRoleColor},Ht=Reflect.get(vt,this.contextUserProfile)??{},$e={...Lt,...Ht,avatar:this.resolveAvatar(Ht.avatar??this.contextUserAvatar)},Ft=this.contextMessageDeleted?n`<em class="discord-message-deleted">Original message was deleted</em>`:this.contextMessageReply;return n`
			${I(this.compactMode,()=>n`<div class="discord-reply-badge">${rs()}</div>`,()=>n`<img class="discord-replied-message-avatar" src="${Z(R.avatar)}" alt="${Z(R.author)}" />`)}
			<span class="discord-replied-message-username" style=${Be({color:R.roleColor??""})}>${R.author}</span>
			<span> used </span>
			${I(this.type==="slash_command",()=>n`<div class="discord-replied-message-content discord-slash-command-name">
						${os()}<span>${this.command}</span>
					</div>`)}
			${I(this.type==="user_command",()=>n`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${Mi({class:"discord-arrow-right-icon"})}
						<div class="discord-context-user">
							${I(!this.compactMode,()=>n`<img
										class="discord-replied-message-avatar"
										src="${Z($e.avatar)}"
										alt="${Z($e.author)}"
									/>`)}
							<span class="discord-replied-message-username" style=${Be({color:$e.roleColor??""})}
								>${$e.author}</span
							>
						</div>`)}
			${I(this.type==="message_command",()=>n`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${Mi({class:"discord-arrow-right-icon"})}
						${I(!this.contextMessageDeleted,()=>n`<div class="discord-context-user">
									${I(!this.compactMode,()=>I(!this.contextUserOfficialApplication,()=>n`<img
													class="discord-replied-message-avatar"
													src="${Z($e.avatar)}"
													alt="${Z($e.author)}"
												/>`,()=>n`<img
													class="discord-replied-message-avatar"
													src="${Z(Pe.blue)}"
													alt="OFFICIALAPPLICATION"
												/>`))}
									${I($e.bot,()=>n`<span class="discord-application-tag">${$e.verified?Ne():""}App</span>`,()=>I(this.contextUserServer,()=>n`<span class="discord-application-tag">SERVER</span>`,()=>I(this.contextUserOfficialApplication,()=>n`<span class="discord-application-tag">${Ne()}OFFICIAL</span>`)))}
									<span class="discord-replied-message-username" style=${Be({color:$e.roleColor??""})}
										>${$e.author}</span
									><span></span>
								</div>`,()=>I(this.contextMessageDeleted,()=>ns({class:"discord-message-margintop",style:"margin-right: 3px;"})))}
						<div class="discord-replied-message-content discord-message-margintop">${Ft}</div>
						${I(this.contextCommandReply&&!this.contextMessageDeleted,()=>Ut({class:"discord-replied-message-content-icon discord-message-margintop"}),()=>I(this.contextAttachmentReply,()=>Rt({class:"discord-replied-message-content-icon discord-message-margintop"})))} `)}
		`}static{F(t,s)}};return nt=t})();var wr=T`
	<path
		fill="currentColor"
		d="M10 5V3H5.375C4.06519 3 3 4.06519 3 5.375V18.625C3 19.936 4.06519 21 5.375 21H18.625C19.936 21 21 19.936 21 18.625V14H19V19H5V5H10Z"
	/>
	<path fill="currentColor" d="M21 2.99902H14V4.99902H17.586L9.29297 13.292L10.707 14.706L19 6.41302V9.99902H21V2.99902Z"
	/>
`;function hs(e={}){return n`<svg ${E(e)} class="discord-button-launch" aria-hidden="false" width="16" height="16" viewBox="0 0 24 24">
		${wr}
	</svg>`}var ut=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},Se=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},vc=(()=>{let e=[ie("discord-button")],i,s=[],t,a=G,c,r=[],l=[],y,_=[],h=[],o,H=[],g=[],b,v=[],m=[],z,U=[],N=[],J,S=[],k=[];var Y=class extends a{static{t=this}static{let L=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(c=[p({reflect:!0,attribute:"emoji"})],y=[p({reflect:!0,attribute:"emoji-name"})],o=[p({reflect:!0,attribute:"url"})],b=[p({type:Boolean,reflect:!0,attribute:"disabled"})],z=[p({reflect:!0,attribute:"type"})],J=[p({reflect:!0,attribute:"modal-id"})],ut(this,null,c,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(j)=>("emoji"in j),get:(j)=>j.emoji,set:(j,Q)=>{j.emoji=Q}},metadata:L},r,l),ut(this,null,y,{kind:"accessor",name:"emojiName",static:!1,private:!1,access:{has:(j)=>("emojiName"in j),get:(j)=>j.emojiName,set:(j,Q)=>{j.emojiName=Q}},metadata:L},_,h),ut(this,null,o,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(j)=>("url"in j),get:(j)=>j.url,set:(j,Q)=>{j.url=Q}},metadata:L},H,g),ut(this,null,b,{kind:"accessor",name:"disabled",static:!1,private:!1,access:{has:(j)=>("disabled"in j),get:(j)=>j.disabled,set:(j,Q)=>{j.disabled=Q}},metadata:L},v,m),ut(this,null,z,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(j)=>("type"in j),get:(j)=>j.type,set:(j,Q)=>{j.type=Q}},metadata:L},U,N),ut(this,null,J,{kind:"accessor",name:"modalId",static:!1,private:!1,access:{has:(j)=>("modalId"in j),get:(j)=>j.modalId,set:(j,Q)=>{j.modalId=Q}},metadata:L},S,k),ut(null,i={value:t},e,{kind:"class",name:t.name,metadata:L},null,s),Y=t=i.value,L)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:L})}static styles=te`
		:host > *:first-child {
			display: flex;
			justify-content: center;
			align-items: center;
			cursor: pointer;
			margin: 4px 8px 4px 0;
			padding: 2px 16px;
			width: auto;
			height: 32px;
			min-width: 60px;
			min-height: 32px;
			-webkit-transition:
				background-color 0.17s ease,
				color 0.17s ease;
			transition:
				background-color 0.17s ease,
				color 0.17s ease;
			border-radius: 3px;
			font-size: 14px;
			font-weight: 500;
			line-height: 16px;
			text-decoration: none !important;
			/* CSS Reset to unset button styling */
			border-width: unset;
			border-style: unset;
			border-color: unset;
			border-image: unset;
			box-sizing: unset;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
		}

		.success {
			color: #fff;
			background-color: #3ba55d;
		}

		.success.hoverable:hover {
			background-color: #2d7d46;
		}

		.destructive {
			color: #fff;
			background-color: #ed4245;
		}

		.destructive.hoverable:hover {
			background-color: #c03537;
		}

		.primary {
			color: #fff;
			background-color: #5865f2;
		}

		.primary.hoverable:hover {
			background-color: #4752c4;
		}

		.secondary {
			color: #fff;
			background-color: #4f545c;
		}

		.secondary.hoverable:hover {
			background-color: #5d6269;
		}

		.disabled {
			cursor: not-allowed !important;
			opacity: 0.5;
		}

		.launch {
			margin-left: 8px;
		}

		.emoji {
			margin-right: 4px;
			object-fit: contain;
			width: 1.375em;
			height: 1.375em;
			vertical-align: bottom;
		}
	`;#e=Se(this,r,void 0);get emoji(){return this.#e}set emoji(L){this.#e=L}#t=(Se(this,l),Se(this,_,"emoji"));get emojiName(){return this.#t}set emojiName(L){this.#t=L}#i=(Se(this,h),Se(this,H,void 0));get url(){return this.#i}set url(L){this.#i=L}#s=(Se(this,g),Se(this,v,!1));get disabled(){return this.#s}set disabled(L){this.#s=L}#a=(Se(this,m),Se(this,U,"secondary"));get type(){return this.#a}set type(L){this.#a=L}#r=(Se(this,N),Se(this,S,void 0));get modalId(){return this.#r}set modalId(L){this.#r=L}validButtonTypes=(Se(this,k),new Set(["primary","secondary","success","destructive"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordButton `type` prop must be a string.");else if(!this.validButtonTypes.has(this.type))throw RangeError("DiscordButton `type` prop must be one of: 'primary', 'secondary', 'success', 'destructive'")}}checkParentElement(){if(this.parentElement?.tagName.toLowerCase()!=="discord-action-row")throw new ts("All <discord-button> components must be direct children of <discord-action-row>.")}handleButtonClick(){if(this.modalId){let L=this.parentElement?.parentElement?.parentElement?.parentElement;if(L?.tagName?.toLowerCase()==="discord-messages"){let j=L?.querySelector("discord-modal"),Q=j?.shadowRoot?.querySelector(`dialog#${this.modalId}`),le=Q?.querySelector("div.discord-modal-box");if(Q instanceof HTMLDialogElement&&le instanceof HTMLDivElement){if(Q.showModal(),le.style.display="flex",j){let ce=globalThis.getComputedStyle(globalThis.document.body).overflow;j.originalBodyOverflow=ce,globalThis.document.body.style.overflow="hidden"}}}}}render(){this.checkType(),this.checkParentElement();let L=this.url&&!this.disabled,j=n`
			${I(this.emoji,()=>n`<img src=${this.emoji} alt=${this.emojiName} draggable="true" class="emoji" />`)}
			<span>
				<slot></slot>
			</span>
			${I(this.url,()=>hs())}
		`;if(L)return n`<a class="secondary" href=${this.url} target="_blank" rel="noopener noreferrer">${j}</a>`;return n`<button
			class=${Le({[this.type]:!0,disabled:this.disabled,hoverable:!this.disabled})}
			@click=${this.handleButtonClick}
		>
			${j}
		</button>`}static{Se(t,s)}};return Y=t})();var Hr=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},$r=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},bc=(()=>{let e=[ie("discord-attachments")],i,s=[],t,a=G;var c=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Hr(null,i={value:t},e,{kind:"class",name:t.name,metadata:r},null,s),c=t=i.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=te`
		:host {
			display: grid;
			grid-auto-flow: row;
			grid-row-gap: 0.25rem;
			text-indent: 0;
			min-height: 0;
			min-width: 0;
			padding-top: 0.125rem;
			padding-bottom: 0.125rem;
			position: relative;
		}

		:host > * {
			justify-self: start;
			-ms-flex-item-align: start;
			align-self: start;
		}
	`;render(){return n`<slot></slot>`}static{$r(t,s)}};return c=t})();var kr=function(e,i,s,t,a,c){function r(z){if(z!==void 0&&typeof z!=="function")throw TypeError("Function expected");return z}var l=t.kind,y=l==="getter"?"get":l==="setter"?"set":"value",_=!i&&e?t.static?e:e.prototype:null,h=i||(_?Object.getOwnPropertyDescriptor(_,t.name):{}),o,H=!1;for(var g=s.length-1;g>=0;g--){var b={};for(var v in t)b[v]=v==="access"?{}:t[v];for(var v in t.access)b.access[v]=t.access[v];b.addInitializer=function(z){if(H)throw TypeError("Cannot add initializers after decoration has completed");c.push(r(z||null))};var m=(0,s[g])(l==="accessor"?{get:h.get,set:h.set}:h[y],b);if(l==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(l==="field")a.unshift(o);else h[y]=o}if(_)Object.defineProperty(_,t.name,h);H=!0},Cr=function(e,i,s){var t=arguments.length>2;for(var a=0;a<i.length;a++)s=t?i[a].call(e,s):i[a].call(e);return t?s:void 0},Hc=(()=>{let e=[ie("discord-action-row")],i,s=[],t,a=G;var c=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(kr(null,i={value:t},e,{kind:"class",name:t.name,metadata:r},null,s),c=t=i.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=te`
		:host {
			display: flex;
			flex-wrap: wrap;
		}
	`;render(){return n`<slot></slot>`}static{Cr(t,s)}};return c=t})();

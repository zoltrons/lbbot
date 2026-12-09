/*! Bundle of @skyra/discord-components-core 4.0.2 with lit 3.3.3, lit-html, lit-element,
 * @lit/reactive-element and @lit/context, for the demo on the lbbot site.
 * Only the components the demo uses, so the page loads half the code.
 * Rebuild: in an empty folder, npm i @skyra/discord-components-core@4.0.2, write entry.js with one line per tag
 * the demo uses, import "@skyra/discord-components-core/discord-<tag>.js"; for messages, message, embed,
 * embed-description, embed-footer, command, button, attachments and action-row,
 * then  bun build entry.js --production --outfile site/discord-components.js (--production drops Lit's dev mode) and put this comment back on top.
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
class et extends Event{constructor(e,s,i,t){super("context-request",{bubbles:!0,composed:!0}),this.context=e,this.contextTarget=s,this.callback=i,this.subscribe=t??!1}}function zt(e){return e}class _t{constructor(e,s,i,t){if(this.subscribe=!1,this.provided=!1,this.value=void 0,this.t=(a,d)=>{this.unsubscribe&&(this.unsubscribe!==d&&(this.provided=!1,this.unsubscribe()),this.subscribe||this.unsubscribe()),this.value=a,this.host.requestUpdate(),this.provided&&!this.subscribe||(this.provided=!0,this.callback&&this.callback(a,d)),this.unsubscribe=d},this.host=e,s.context!==void 0){let a=s;this.context=a.context,this.callback=a.callback,this.subscribe=a.subscribe??!1}else this.context=s,this.callback=i,this.subscribe=t??!1;this.host.addController(this)}hostConnected(){this.dispatchRequest()}hostDisconnected(){this.unsubscribe&&(this.unsubscribe(),this.unsubscribe=void 0)}dispatchRequest(){this.host.dispatchEvent(new et(this.context,this.host,this.t,this.subscribe))}}class vs{get value(){return this.o}set value(e){this.setValue(e)}setValue(e,s=!1){let i=s||!Object.is(e,this.o);this.o=e,i&&this.updateObservers()}constructor(e){this.subscriptions=new Map,this.updateObservers=()=>{for(let[s,{disposer:i}]of this.subscriptions)s(this.o,i)},e!==void 0&&(this.value=e)}addCallback(e,s,i){if(!i)return void e(this.value);this.subscriptions.has(e)||this.subscriptions.set(e,{disposer:()=>{this.subscriptions.delete(e)},consumerHost:s});let{disposer:t}=this.subscriptions.get(e);e(this.value,t)}clearCallbacks(){this.subscriptions.clear()}}class Gs extends Event{constructor(e,s){super("context-provider",{bubbles:!0,composed:!0}),this.context=e,this.contextTarget=s}}class bt extends vs{constructor(e,s,i){super(s.context!==void 0?s.initialValue:i),this.onContextRequest=(t)=>{if(t.context!==this.context)return;let a=t.contextTarget??t.composedPath()[0];a!==this.host&&(t.stopPropagation(),this.addCallback(t.callback,a,t.subscribe))},this.onProviderRequest=(t)=>{if(t.context!==this.context)return;if((t.contextTarget??t.composedPath()[0])===this.host)return;let a=new Set;for(let[d,{consumerHost:r}]of this.subscriptions)a.has(d)||(a.add(d),r.dispatchEvent(new et(this.context,r,d,!0)));t.stopPropagation()},this.host=e,s.context!==void 0?this.context=s.context:this.context=s,this.attachListeners(),this.host.addController?.(this)}attachListeners(){this.host.addEventListener("context-request",this.onContextRequest),this.host.addEventListener("context-provider",this.onProviderRequest)}hostConnected(){this.host.dispatchEvent(new Gs(this.context,this.host))}}function xt({context:e}){return(s,i)=>{let t=new WeakMap;if(typeof i=="object")return{get(){return s.get.call(this)},set(a){return t.get(this).setValue(a),s.set.call(this,a)},init(a){return t.set(this,new bt(this,{context:e,initialValue:a})),a}};{s.constructor.addInitializer((r)=>{t.set(r,new bt(r,{context:e}))});let a=Object.getOwnPropertyDescriptor(s,i),d;if(a===void 0){let r=new WeakMap;d={get(){return r.get(this)},set(n){t.get(this).setValue(n),r.set(this,n)},configurable:!0,enumerable:!0}}else{let r=a.set;d={...a,set(n){t.get(this).setValue(n),r?.call(this,n)}}}return void Object.defineProperty(s,i,d)}}}function oe({context:e,subscribe:s}){return(i,t)=>{typeof t=="object"?t.addInitializer(function(){new _t(this,{context:e,callback:(a)=>{i.set.call(this,a)},subscribe:s})}):i.constructor.addInitializer((a)=>{new _t(a,{context:e,callback:(d)=>{a[t]=d},subscribe:s})})}}var St=globalThis,Dt=St.ShadowRoot&&(St.ShadyCSS===void 0||St.ShadyCSS.nativeShadow)&&"adoptedStyleSheets"in Document.prototype&&"replace"in CSSStyleSheet.prototype,fs=Symbol(),Ks=new WeakMap;class Bt{constructor(e,s,i){if(this._$cssResult$=!0,i!==fs)throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");this.cssText=e,this.t=s}get styleSheet(){let e=this.o,s=this.t;if(Dt&&e===void 0){let i=s!==void 0&&s.length===1;i&&(e=Ks.get(s)),e===void 0&&((this.o=e=new CSSStyleSheet).replaceSync(this.cssText),i&&Ks.set(s,e))}return e}toString(){return this.cssText}}var Js=(e)=>new Bt(typeof e=="string"?e:e+"",void 0,fs),Y=(e,...s)=>{let i=e.length===1?e[0]:s.reduce((t,a,d)=>t+((r)=>{if(r._$cssResult$===!0)return r.cssText;if(typeof r=="number")return r;throw Error("Value passed to 'css' function must be a 'css' function result: "+r+". Use 'unsafeCSS' to pass non-literal values, but take care to ensure page security.")})(a)+e[d+1],e[0]);return new Bt(i,e,fs)},Qs=(e,s)=>{if(Dt)e.adoptedStyleSheets=s.map((i)=>i instanceof CSSStyleSheet?i:i.styleSheet);else for(let i of s){let t=document.createElement("style"),a=St.litNonce;a!==void 0&&t.setAttribute("nonce",a),t.textContent=i.cssText,e.appendChild(t)}},ps=Dt?(e)=>e:(e)=>e instanceof CSSStyleSheet?((s)=>{let i="";for(let t of s.cssRules)i+=t.cssText;return Js(i)})(e):e;var{is:yi,defineProperty:Mi,getOwnPropertyDescriptor:Hi,getOwnPropertyNames:wi,getOwnPropertySymbols:$i,getPrototypeOf:ki}=Object,Ot=globalThis,Xs=Ot.trustedTypes,Ci=Xs?Xs.emptyScript:"",Ti=Ot.reactiveElementPolyfillSupport,yt=(e,s)=>e,Mt={toAttribute(e,s){switch(s){case Boolean:e=e?Ci:null;break;case Object:case Array:e=e==null?e:JSON.stringify(e)}return e},fromAttribute(e,s){let i=e;switch(s){case Boolean:i=e!==null;break;case Number:i=e===null?null:Number(e);break;case Object:case Array:try{i=JSON.parse(e)}catch(t){i=null}}return i}},Ut=(e,s)=>!yi(e,s),Ys={attribute:!0,type:String,converter:Mt,reflect:!1,useDefault:!1,hasChanged:Ut};Symbol.metadata??=Symbol("metadata"),Ot.litPropertyMetadata??=new WeakMap;class Xe extends HTMLElement{static addInitializer(e){this._$Ei(),(this.l??=[]).push(e)}static get observedAttributes(){return this.finalize(),this._$Eh&&[...this._$Eh.keys()]}static createProperty(e,s=Ys){if(s.state&&(s.attribute=!1),this._$Ei(),this.prototype.hasOwnProperty(e)&&((s=Object.create(s)).wrapped=!0),this.elementProperties.set(e,s),!s.noAccessor){let i=Symbol(),t=this.getPropertyDescriptor(e,i,s);t!==void 0&&Mi(this.prototype,e,t)}}static getPropertyDescriptor(e,s,i){let{get:t,set:a}=Hi(this.prototype,e)??{get(){return this[s]},set(d){this[s]=d}};return{get:t,set(d){let r=t?.call(this);a?.call(this,d),this.requestUpdate(e,r,i)},configurable:!0,enumerable:!0}}static getPropertyOptions(e){return this.elementProperties.get(e)??Ys}static _$Ei(){if(this.hasOwnProperty(yt("elementProperties")))return;let e=ki(this);e.finalize(),e.l!==void 0&&(this.l=[...e.l]),this.elementProperties=new Map(e.elementProperties)}static finalize(){if(this.hasOwnProperty(yt("finalized")))return;if(this.finalized=!0,this._$Ei(),this.hasOwnProperty(yt("properties"))){let s=this.properties,i=[...wi(s),...$i(s)];for(let t of i)this.createProperty(t,s[t])}let e=this[Symbol.metadata];if(e!==null){let s=litPropertyMetadata.get(e);if(s!==void 0)for(let[i,t]of s)this.elementProperties.set(i,t)}this._$Eh=new Map;for(let[s,i]of this.elementProperties){let t=this._$Eu(s,i);t!==void 0&&this._$Eh.set(t,s)}this.elementStyles=this.finalizeStyles(this.styles)}static finalizeStyles(e){let s=[];if(Array.isArray(e)){let i=new Set(e.flat(1/0).reverse());for(let t of i)s.unshift(ps(t))}else e!==void 0&&s.push(ps(e));return s}static _$Eu(e,s){let i=s.attribute;return i===!1?void 0:typeof i=="string"?i:typeof e=="string"?e.toLowerCase():void 0}constructor(){super(),this._$Ep=void 0,this.isUpdatePending=!1,this.hasUpdated=!1,this._$Em=null,this._$Ev()}_$Ev(){this._$ES=new Promise((e)=>this.enableUpdating=e),this._$AL=new Map,this._$E_(),this.requestUpdate(),this.constructor.l?.forEach((e)=>e(this))}addController(e){(this._$EO??=new Set).add(e),this.renderRoot!==void 0&&this.isConnected&&e.hostConnected?.()}removeController(e){this._$EO?.delete(e)}_$E_(){let e=new Map,s=this.constructor.elementProperties;for(let i of s.keys())this.hasOwnProperty(i)&&(e.set(i,this[i]),delete this[i]);e.size>0&&(this._$Ep=e)}createRenderRoot(){let e=this.shadowRoot??this.attachShadow(this.constructor.shadowRootOptions);return Qs(e,this.constructor.elementStyles),e}connectedCallback(){this.renderRoot??=this.createRenderRoot(),this.enableUpdating(!0),this._$EO?.forEach((e)=>e.hostConnected?.())}enableUpdating(e){}disconnectedCallback(){this._$EO?.forEach((e)=>e.hostDisconnected?.())}attributeChangedCallback(e,s,i){this._$AK(e,i)}_$ET(e,s){let i=this.constructor.elementProperties.get(e),t=this.constructor._$Eu(e,i);if(t!==void 0&&i.reflect===!0){let a=(i.converter?.toAttribute!==void 0?i.converter:Mt).toAttribute(s,i.type);this._$Em=e,a==null?this.removeAttribute(t):this.setAttribute(t,a),this._$Em=null}}_$AK(e,s){let i=this.constructor,t=i._$Eh.get(e);if(t!==void 0&&this._$Em!==t){let a=i.getPropertyOptions(t),d=typeof a.converter=="function"?{fromAttribute:a.converter}:a.converter?.fromAttribute!==void 0?a.converter:Mt;this._$Em=t;let r=d.fromAttribute(s,a.type);this[t]=r??this._$Ej?.get(t)??r,this._$Em=null}}requestUpdate(e,s,i,t=!1,a){if(e!==void 0){let d=this.constructor;if(t===!1&&(a=this[e]),i??=d.getPropertyOptions(e),!((i.hasChanged??Ut)(a,s)||i.useDefault&&i.reflect&&a===this._$Ej?.get(e)&&!this.hasAttribute(d._$Eu(e,i))))return;this.C(e,s,i)}this.isUpdatePending===!1&&(this._$ES=this._$EP())}C(e,s,{useDefault:i,reflect:t,wrapped:a},d){i&&!(this._$Ej??=new Map).has(e)&&(this._$Ej.set(e,d??s??this[e]),a!==!0||d!==void 0)||(this._$AL.has(e)||(this.hasUpdated||i||(s=void 0),this._$AL.set(e,s)),t===!0&&this._$Em!==e&&(this._$Eq??=new Set).add(e))}async _$EP(){this.isUpdatePending=!0;try{await this._$ES}catch(s){Promise.reject(s)}let e=this.scheduleUpdate();return e!=null&&await e,!this.isUpdatePending}scheduleUpdate(){return this.performUpdate()}performUpdate(){if(!this.isUpdatePending)return;if(!this.hasUpdated){if(this.renderRoot??=this.createRenderRoot(),this._$Ep){for(let[t,a]of this._$Ep)this[t]=a;this._$Ep=void 0}let i=this.constructor.elementProperties;if(i.size>0)for(let[t,a]of i){let{wrapped:d}=a,r=this[t];d!==!0||this._$AL.has(t)||r===void 0||this.C(t,void 0,a,r)}}let e=!1,s=this._$AL;try{e=this.shouldUpdate(s),e?(this.willUpdate(s),this._$EO?.forEach((i)=>i.hostUpdate?.()),this.update(s)):this._$EM()}catch(i){throw e=!1,this._$EM(),i}e&&this._$AE(s)}willUpdate(e){}_$AE(e){this._$EO?.forEach((s)=>s.hostUpdated?.()),this.hasUpdated||(this.hasUpdated=!0,this.firstUpdated(e)),this.updated(e)}_$EM(){this._$AL=new Map,this.isUpdatePending=!1}get updateComplete(){return this.getUpdateComplete()}getUpdateComplete(){return this._$ES}shouldUpdate(e){return!0}update(e){this._$Eq&&=this._$Eq.forEach((s)=>this._$ET(s,this[s])),this._$EM()}updated(e){}firstUpdated(e){}}Xe.elementStyles=[],Xe.shadowRootOptions={mode:"open"},Xe[yt("elementProperties")]=new Map,Xe[yt("finalized")]=new Map,Ti?.({ReactiveElement:Xe}),(Ot.reactiveElementVersions??=[]).push("2.1.2");var us=globalThis,ei=(e)=>e,Rt=us.trustedTypes,ti=Rt?Rt.createPolicy("lit-html",{createHTML:(e)=>e}):void 0;var Be=`lit$${Math.random().toFixed(9).slice(2)}$`,gs="?"+Be,Ai=`<${gs}>`,it=document,wt=()=>it.createComment(""),$t=(e)=>e===null||typeof e!="object"&&typeof e!="function",zs=Array.isArray,hi=(e)=>zs(e)||typeof e?.[Symbol.iterator]=="function";var Ht=/<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g,si=/-->/g,ii=/>/g,tt=RegExp(`>|[ 	
\f\r](?:([^\\s"'>=/]+)([ 	
\f\r]*=[ 	
\f\r]*(?:[^ 	
\f\r"'\`<>=]|("|')|))|$)`,"g"),ai=/'/g,ri=/"/g,li=/^(?:script|style|textarea|title)$/i,_s=(e)=>(s,...i)=>({_$litType$:e,strings:s,values:i}),l=_s(1),T=_s(2),hr=_s(3),Ce=Symbol.for("lit-noChange"),ae=Symbol.for("lit-nothing"),oi=new WeakMap,st=it.createTreeWalker(it,129);function ni(e,s){if(!zs(e)||!e.hasOwnProperty("raw"))throw Error("invalid template strings array");return ti!==void 0?ti.createHTML(s):s}var ci=(e,s)=>{let i=e.length-1,t=[],a,d=s===2?"<svg>":s===3?"<math>":"",r=Ht;for(let n=0;n<i;n++){let b=e[n],z,h,o=-1,w=0;for(;w<b.length&&(r.lastIndex=w,h=r.exec(b),h!==null);)w=r.lastIndex,r===Ht?h[1]==="!--"?r=si:h[1]!==void 0?r=ii:h[2]!==void 0?(li.test(h[2])&&(a=RegExp("</"+h[2],"g")),r=tt):h[3]!==void 0&&(r=tt):r===tt?h[0]===">"?(r=a??Ht,o=-1):h[1]===void 0?o=-2:(o=r.lastIndex-h[2].length,z=h[1],r=h[3]===void 0?tt:h[3]==='"'?ri:ai):r===ri||r===ai?r=tt:r===si||r===ii?r=Ht:(r=tt,a=void 0);let _=r===tt&&e[n+1].startsWith("/>")?" ":"";d+=r===Ht?b+Ai:o>=0?(t.push(z),b.slice(0,o)+"$lit$"+b.slice(o)+Be+_):b+Be+(o===-2?n:_)}return[ni(e,d+(e[i]||"<?>")+(s===2?"</svg>":s===3?"</math>":"")),t]};class kt{constructor({strings:e,_$litType$:s},i){let t;this.parts=[];let a=0,d=0,r=e.length-1,n=this.parts,[b,z]=ci(e,s);if(this.el=kt.createElement(b,i),st.currentNode=this.el.content,s===2||s===3){let h=this.el.content.firstChild;h.replaceWith(...h.childNodes)}for(;(t=st.nextNode())!==null&&n.length<r;){if(t.nodeType===1){if(t.hasAttributes())for(let h of t.getAttributeNames())if(h.endsWith("$lit$")){let o=z[d++],w=t.getAttribute(h).split(Be),_=/([.?@])?(.*)/.exec(o);n.push({type:1,index:a,name:_[2],strings:w,ctor:_[1]==="."?xs:_[1]==="?"?ys:_[1]==="@"?Ms:dt}),t.removeAttribute(h)}else h.startsWith(Be)&&(n.push({type:6,index:a}),t.removeAttribute(h));if(li.test(t.tagName)){let h=t.textContent.split(Be),o=h.length-1;if(o>0){t.textContent=Rt?Rt.emptyScript:"";for(let w=0;w<o;w++)t.append(h[w],wt()),st.nextNode(),n.push({type:2,index:++a});t.append(h[o],wt())}}}else if(t.nodeType===8)if(t.data===gs)n.push({type:2,index:a});else{let h=-1;for(;(h=t.data.indexOf(Be,h+1))!==-1;)n.push({type:7,index:a}),h+=Be.length-1}a++}}static createElement(e,s){let i=it.createElement("template");return i.innerHTML=e,i}}function at(e,s,i=e,t){if(s===Ce)return s;let a=t!==void 0?i._$Co?.[t]:i._$Cl,d=$t(s)?void 0:s._$litDirective$;return a?.constructor!==d&&(a?._$AO?.(!1),d===void 0?a=void 0:(a=new d(e),a._$AT(e,i,t)),t!==void 0?(i._$Co??=[])[t]=a:i._$Cl=a),a!==void 0&&(s=at(e,a._$AS(e,s.values),a,t)),s}class bs{constructor(e,s){this._$AV=[],this._$AN=void 0,this._$AD=e,this._$AM=s}get parentNode(){return this._$AM.parentNode}get _$AU(){return this._$AM._$AU}u(e){let{el:{content:s},parts:i}=this._$AD,t=(e?.creationScope??it).importNode(s,!0);st.currentNode=t;let a=st.nextNode(),d=0,r=0,n=i[0];for(;n!==void 0;){if(d===n.index){let b;n.type===2?b=new ct(a,a.nextSibling,this,e):n.type===1?b=new n.ctor(a,n.name,n.strings,this,e):n.type===6&&(b=new Hs(a,this,e)),this._$AV.push(b),n=i[++r]}d!==n?.index&&(a=st.nextNode(),d++)}return st.currentNode=it,t}p(e){let s=0;for(let i of this._$AV)i!==void 0&&(i.strings!==void 0?(i._$AI(e,i,s),s+=i.strings.length-2):i._$AI(e[s])),s++}}class ct{get _$AU(){return this._$AM?._$AU??this._$Cv}constructor(e,s,i,t){this.type=2,this._$AH=ae,this._$AN=void 0,this._$AA=e,this._$AB=s,this._$AM=i,this.options=t,this._$Cv=t?.isConnected??!0}get parentNode(){let e=this._$AA.parentNode,s=this._$AM;return s!==void 0&&e?.nodeType===11&&(e=s.parentNode),e}get startNode(){return this._$AA}get endNode(){return this._$AB}_$AI(e,s=this){e=at(this,e,s),$t(e)?e===ae||e==null||e===""?(this._$AH!==ae&&this._$AR(),this._$AH=ae):e!==this._$AH&&e!==Ce&&this._(e):e._$litType$!==void 0?this.$(e):e.nodeType!==void 0?this.T(e):hi(e)?this.k(e):this._(e)}O(e){return this._$AA.parentNode.insertBefore(e,this._$AB)}T(e){this._$AH!==e&&(this._$AR(),this._$AH=this.O(e))}_(e){this._$AH!==ae&&$t(this._$AH)?this._$AA.nextSibling.data=e:this.T(it.createTextNode(e)),this._$AH=e}$(e){let{values:s,_$litType$:i}=e,t=typeof i=="number"?this._$AC(e):(i.el===void 0&&(i.el=kt.createElement(ni(i.h,i.h[0]),this.options)),i);if(this._$AH?._$AD===t)this._$AH.p(s);else{let a=new bs(t,this),d=a.u(this.options);a.p(s),this.T(d),this._$AH=a}}_$AC(e){let s=oi.get(e.strings);return s===void 0&&oi.set(e.strings,s=new kt(e)),s}k(e){zs(this._$AH)||(this._$AH=[],this._$AR());let s=this._$AH,i,t=0;for(let a of e)t===s.length?s.push(i=new ct(this.O(wt()),this.O(wt()),this,this.options)):i=s[t],i._$AI(a),t++;t<s.length&&(this._$AR(i&&i._$AB.nextSibling,t),s.length=t)}_$AR(e=this._$AA.nextSibling,s){for(this._$AP?.(!1,!0,s);e!==this._$AB;){let i=ei(e).nextSibling;ei(e).remove(),e=i}}setConnected(e){this._$AM===void 0&&(this._$Cv=e,this._$AP?.(e))}}class dt{get tagName(){return this.element.tagName}get _$AU(){return this._$AM._$AU}constructor(e,s,i,t,a){this.type=1,this._$AH=ae,this._$AN=void 0,this.element=e,this.name=s,this._$AM=t,this.options=a,i.length>2||i[0]!==""||i[1]!==""?(this._$AH=Array(i.length-1).fill(new String),this.strings=i):this._$AH=ae}_$AI(e,s=this,i,t){let a=this.strings,d=!1;if(a===void 0)e=at(this,e,s,0),d=!$t(e)||e!==this._$AH&&e!==Ce,d&&(this._$AH=e);else{let r=e,n,b;for(e=a[0],n=0;n<a.length-1;n++)b=at(this,r[i+n],s,n),b===Ce&&(b=this._$AH[n]),d||=!$t(b)||b!==this._$AH[n],b===ae?e=ae:e!==ae&&(e+=(b??"")+a[n+1]),this._$AH[n]=b}d&&!t&&this.j(e)}j(e){e===ae?this.element.removeAttribute(this.name):this.element.setAttribute(this.name,e??"")}}class xs extends dt{constructor(){super(...arguments),this.type=3}j(e){this.element[this.name]=e===ae?void 0:e}}class ys extends dt{constructor(){super(...arguments),this.type=4}j(e){this.element.toggleAttribute(this.name,!!e&&e!==ae)}}class Ms extends dt{constructor(e,s,i,t,a){super(e,s,i,t,a),this.type=5}_$AI(e,s=this){if((e=at(this,e,s,0)??ae)===Ce)return;let i=this._$AH,t=e===ae&&i!==ae||e.capture!==i.capture||e.once!==i.once||e.passive!==i.passive,a=e!==ae&&(i===ae||t);t&&this.element.removeEventListener(this.name,this,i),a&&this.element.addEventListener(this.name,this,e),this._$AH=e}handleEvent(e){typeof this._$AH=="function"?this._$AH.call(this.options?.host??this.element,e):this._$AH.handleEvent(e)}}class Hs{constructor(e,s,i){this.element=e,this.type=6,this._$AN=void 0,this._$AM=s,this.options=i}get _$AU(){return this._$AM._$AU}_$AI(e){at(this,e)}}var di={M:"$lit$",P:Be,A:gs,C:1,L:ci,R:bs,D:hi,V:at,I:ct,H:dt,N:ys,U:Ms,B:xs,F:Hs},Vi=us.litHtmlPolyfillSupport;Vi?.(kt,ct),(us.litHtmlVersions??=[]).push("3.3.3");var mi=(e,s,i)=>{let t=i?.renderBefore??s,a=t._$litPart$;if(a===void 0){let d=i?.renderBefore??null;t._$litPart$=a=new ct(s.insertBefore(wt(),d),d,void 0,i??{})}return a._$AI(e),a};var ws=globalThis;class Q extends Xe{constructor(){super(...arguments),this.renderOptions={host:this},this._$Do=void 0}createRenderRoot(){let e=super.createRenderRoot();return this.renderOptions.renderBefore??=e.firstChild,e}update(e){let s=this.render();this.hasUpdated||(this.renderOptions.isConnected=this.isConnected),super.update(e),this._$Do=mi(s,this.renderRoot,this.renderOptions)}connectedCallback(){super.connectedCallback(),this._$Do?.setConnected(!0)}disconnectedCallback(){super.disconnectedCallback(),this._$Do?.setConnected(!1)}render(){return Ce}}Q._$litElement$=!0,Q.finalized=!0,ws.litElementHydrateSupport?.({LitElement:Q});var Ei=ws.litElementPolyfillSupport;Ei?.({LitElement:Q});(ws.litElementVersions??=[]).push("4.2.2");var te=(e)=>(s,i)=>{i!==void 0?i.addInitializer(()=>{customElements.define(e,s)}):customElements.define(e,s)};var ji={attribute:!0,type:String,converter:Mt,reflect:!1,hasChanged:Ut},Ii=(e=ji,s,i)=>{let{kind:t,metadata:a}=i,d=globalThis.litPropertyMetadata.get(a);if(d===void 0&&globalThis.litPropertyMetadata.set(a,d=new Map),t==="setter"&&((e=Object.create(e)).wrapped=!0),d.set(i.name,e),t==="accessor"){let{name:r}=i;return{set(n){let b=s.get.call(this);s.set.call(this,n),this.requestUpdate(r,b,e,!0,n)},init(n){return n!==void 0&&this.C(r,void 0,e,n),n}}}if(t==="setter"){let{name:r}=i;return function(n){let b=this[r];s.call(this,n),this.requestUpdate(r,b,e,!0,n)}}throw Error("Unsupported decorator location: "+t)};function f(e){return(s,i)=>typeof i=="object"?Ii(e,s,i):((t,a,d)=>{let r=a.hasOwnProperty(d);return a.constructor.createProperty(d,t),r?Object.getOwnPropertyDescriptor(a,d):void 0})(e,s,i)}function I(e,s,i){return e?s(e):i?.(e)}var{I:Qr}=di;var vi=(e)=>e.strings===void 0;var mt={ATTRIBUTE:1,CHILD:2,PROPERTY:3,BOOLEAN_ATTRIBUTE:4,EVENT:5,ELEMENT:6},rt=(e)=>(...s)=>({_$litDirective$:e,values:s});class ot{constructor(e){}get _$AU(){return this._$AM._$AU}_$AT(e,s,i){this._$Ct=e,this._$AM=s,this._$Ci=i}_$AS(e,s){return this.update(e,s)}update(e,s){return this.render(...s)}}var Ct=(e,s)=>{let i=e._$AN;if(i===void 0)return!1;for(let t of i)t._$AO?.(s,!1),Ct(t,s);return!0},Nt=(e)=>{let s,i;do{if((s=e._$AM)===void 0)break;i=s._$AN,i.delete(e),e=s}while(i?.size===0)},fi=(e)=>{for(let s;s=e._$AM;e=s){let i=s._$AN;if(i===void 0)s._$AN=i=new Set;else if(i.has(e))break;i.add(e),Bi(s)}};function Si(e){this._$AN!==void 0?(Nt(this),this._$AM=e,fi(this)):this._$AM=e}function Di(e,s=!1,i=0){let t=this._$AH,a=this._$AN;if(a!==void 0&&a.size!==0)if(s)if(Array.isArray(t))for(let d=i;d<t.length;d++)Ct(t[d],!1),Nt(t[d]);else t!=null&&(Ct(t,!1),Nt(t));else Ct(this,e)}var Bi=(e)=>{e.type==mt.CHILD&&(e._$AP??=Di,e._$AQ??=Si)};class $s extends ot{constructor(){super(...arguments),this._$AN=void 0}_$AT(e,s,i){super._$AT(e,s,i),fi(this),this.isConnected=e._$AU}_$AO(e,s=!0){e!==this.isConnected&&(this.isConnected=e,e?this.reconnected?.():this.disconnected?.()),s&&(Ct(this,e),Nt(this))}setValue(e){if(vi(this._$Ct))this._$Ct._$AI(e,this);else{let s=[...this._$Ct._$AH];s[this._$Ci]=e,this._$Ct._$AI(s,this,0)}}disconnected(){}reconnected(){}}class pi extends $s{host;element;prevData={};eventData={};render(e){return ae}update(e,[s]){if(this.element!==e.element)this.element=e.element;this.host=e.options?.host??this.element,this.apply(s),this.groom(s),this.prevData={...s}}apply(e){if(!e)return;let{prevData:s,element:i}=this;for(let[t,a]of Object.entries(e)){if(a===s[t])continue;let d=t.slice(1);switch(t[0]){case"@":this.eventData[d]=a,this.applyEvent(d,a);break;case".":i[d]=a;break;case"?":if(a)i.setAttribute(d,"");else i.removeAttribute(d);break;default:if(a===null)i.removeAttribute(t);else i.setAttribute(t,String(a));break}}}groom(e){let{prevData:s,element:i}=this;if(!s)return;for(let[t,a]of Object.entries(s)){let d=t.slice(1);if(!e||!(t in e)&&i[d]===a)switch(t[0]){case"@":this.groomEvent(d,a);break;case".":i[d]=void 0;break;case"?":i.removeAttribute(d);break;default:i.removeAttribute(t);break}}}applyEvent(e,s){let{prevData:i,element:t}=this;if(this.eventData[e]=s,i[e])t.removeEventListener(e,this,s);t.addEventListener(e,this,s)}groomEvent(e,s){let{element:i}=this;Reflect.deleteProperty(this.eventData,e),i.removeEventListener(e,this,s)}handleEvent(e){let s=this.eventData[e.type];if(typeof s==="function")s.call(this.host,e);else s.handleEvent(e)}disconnected(){let{eventData:e,element:s}=this;for(let[i,t]of Object.entries(e)){let a=i.slice(1);s.removeEventListener(a,this,t)}}reconnected(){let{eventData:e,element:s}=this;for(let[i,t]of Object.entries(e)){let a=i.slice(1);s.addEventListener(a,this,t)}}}var A=rt(pi);var Oi=T`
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
`;function Lt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Oi}
	</svg>`}var Ui=T`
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
`;function Ft(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ui}
	</svg>`}var Ri=T`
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
`;function qt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ri}
	</svg>`}var Pi=T`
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
`;function Zt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Pi}
	</svg>`}var Ni=T`
	<path d="M6.563.875h-.438V.438H4.812v1.313h-.438V.875h-.436V.438h-.875v.438h-.438v.875h-.437V.438H.875v.438H.438v1.75h.438v.438h.875v.438h.438v.875h.438v.438h.438v.438h.875v-.438h.438v-.438h.438V3.5h.438v-.437h.875v-.438h.438z" fill="#ff7fc0"/>
	<path d="M3.938 0h-.875v.438h.875zm-1.75 0H.875v.438h1.313zm3.938 0H4.813v.438h1.313zm.438.438h-.438v.438h.438zm.438.438h-.438v1.75h.438zM4.377.438h-.439v.438h.438v.875h.438V.438zm-2.189 0v1.313h.438V.875h.438V.438zm-1.313 0H.438v.438h.438zM.438.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm.875.438H.875v.438h.875zm4.375 0h-.875v.438h.875zm.438-.438h-.438v.438h.438zM5.251 3.938V3.5h-.438v.875h1.75v-.437zM1.75 3.5v.438H.438v.438h1.75V3.5zm-1.313.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm5.25.438H.875v.438h5.25zm.438-.438h-.438v.438h.438zm.438-1.75h-.438v1.75h.438zm-4.376 0h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-.875.875h-.876v.438h.875z" fill="#000"/>
	<path d="M4.813 4.375v.438h-.438v.438h-.437v.438h-.875v-.438h-.438v-.438h-.437v-.438H.438v1.75h.438v.438h5.25v-.438h.438v-1.75z" fill="#6be473"/>
	<path d="M1.75 5.25h-.437v.438h.438zm-.438-.438H.875v.438h.438zM5.25 6.125v-.438h-.438v.438h-.874v-.438h-.875v.438h-.875v-.438H1.75v.438H.875v.438h5.25v-.438zm.438-.875H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438.875h-.438v.438h.438z" fill="#008456"/>
	<path d="M2.625 3.938h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438-.875h-.438v.438h.438zm.875-.438h-.438v.438h.438zm.438-.875h-.438v.875h.438zM3.94 4.813h-.877v.438h.875z" fill="#ff1c90"/>
	<path d="M4.375 5.25h-.437v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-4.813.001v.875h.438v-.438h1.313v-.438zm.438-3.5H.438v.875h.438zM2.189.437H.875v.438h1.313zm.875.438h-.439v.438h.438zm.875-.438h-.876v.438h.875zm1.313 0h-.438v.875h.438V.875h.875V.438z" fill="#f0f0f0"/>
`;function Wt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ni}
	</svg>`}var Li=T`
	<path d="M3.063.875v.438h.875V.875zm.875-.438v.438h1.75V.438zm1.75.438v.438h.438V.875zm.438.438v.438h.438v-.438zm.438.438v2.188h.438V1.75zm-.438 2.188v.875h.438v-.876zm-.438.875v.438h.438v-.438zm-.875.438v.438h.875v-.438zm-.875.438v.438h.875V5.69zm-.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M6.563 1.75h-.438v-.437h-.438V.875H3.938v.438h-.875V.875h-1.75v.438H.875v.438H.438v2.188h.438v.875h.438v.438h.875v.438h.875v.438h.875V5.69h.875v-.438h.875v-.438h.438v-.876h.438z" fill="#ff7fc0"/>
	<path d="M6.563 1.75h-.438v2.188h.438zm-.438 2.188h-.438v.875h.438zm-4.812 0H.875v.875h.438zm4.375.875h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875z" fill="#ff1b90"/>
	<path d="M1.313.438v.438h1.75V.438zM.875.875v.438h.438V.875zm-.437.438v.438h.438v-.438zM0 1.75v2.188h.438V1.75zm.438 2.188v.875h.438v-.875zm.438.875v.438h.438v-.438zm.438.438v.438h.875v-.438zm.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M1.313.875v.438h1.75V.875zm2.625 0v.438h1.75V.875zm-.875.438v.438h.875v-.438z" fill="#f0f0f0"/>
	<path opacity=".6" d="M4.813 2.625v-.437h-.875v.438h-.875v-.438h-.875v.438H1.75v1.313h.438v.438h.879v.438h.875v-.438h.871v-.439h.438V2.625z" fill="#fff"/>
	<path d="M5.688 1.313v.438h.438v-.438zm-4.813 0v.438h.438v-.438zm.438.438v.438h.438V1.75zM.438 1.75v.875h.438V1.75z" fill="#f0f0f0"/>
`;function Gt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Li}
	</svg>`}var Fi=T`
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
`;function Kt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Fi}
	</svg>`}var qi=T`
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
`;function Jt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${qi}
	</svg>`}var Zi=T`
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
`;function Qt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Zi}
	</svg>`}var Wi=T`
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
`;function Xt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Wi}
	</svg>`}var Gi=T`
	<path d="M6.125 2.188v-.875h-.438V.875h-.438V.438h-.875v.438h.438v.438h.438v1.75h-.438v.438h-.438v.438H2.625V3.5h-.437v-.437H1.75v-1.75h.438V.875h.438V.438H1.75v.438h-.437v.438H.875v.875H.438v2.625h.438v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h.438V2.188z" fill="#b79cf8"/>
	<path d="M2.625 0H1.75v.438h.875zM.875 1.313H.438v.875h.438zm1.313 0H1.75v1.75h.438zm2.188 2.188H2.625v.438h1.75z" fill="#000"/>
	<path d="M4.375 3.938h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M.438 2.188H0v2.625h.438zm4.375 4.375H2.188v.438h2.625z" fill="#000"/>
	<path d="M.875 4.375H.438v.438h.438zm4.813.875h-.875v.438H2.188V5.25h-.875v-.438H.875v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h-.438zm.875-.875h-.438v.438h.438z" fill="#816bee"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438z" fill="#000"/>
	<path d="M2.625.438H1.75v.438h.875zM1.75.875h-.437v.438h.438zm-.437.438H.875v.438h.438zm-.438.875H.438v.438h.438zm.438.438H.875v.438h.438zm.875.438H1.75v.438h.438zm.438.438h-.438v.438h.438zm2.625-.438h-.438v.438h.438zM4.813.439h-.438v.438h.438zm0 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063.438h-.438v.438h.438zm-.438.437h-.437v.438h.438zm0 2.188h-.437v.438h.438zm-1.75 1.75H.438v.875h.438zm.438.875H.875v.438h.438zM5.251 0h-.875v.438h.875zm.438 6.125h-.875v.438h.875zm-3.5 0h-.876v.438h.875zm4.374-4.812h-.438v.875h.438zm-1.313 0h-.438v1.75h.438zM7 2.188h-.438v2.625H7zM5.687.438h-.438v.438h.438zm.438.438h-.438v.438h.438zM4.375.438h-.437v.438h.438zm.438.438h-.438v.438h.438zm0 2.188h-.438v.438h.438zm1.75 1.75h-.438v.875h.438zm-.438.875h-.438v.438h.438z" fill="#000"/>
	<path d="M2.188.875H1.75v.438h.438z" fill="#b79cf8"/>
`;function Yt(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Gi}
	</svg>`}var Ki=T`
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
`;function es(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ki}
	</svg>`}var Ji=T`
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
`;function ts(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ji}
	</svg>`}var Qi=T`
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
`;function ss(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Qi}
	</svg>`}var Xi=T`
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
`;function is(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Xi}
	</svg>`}var Yi=T`
	<path d="M5.688 1.313V.875h-.875v.438h-.438V.875h-.437V.438h-.875v.438h-.438v.438h-.437V.875h-.875v.438H.875v1.75h.875v.438h.438v-.438h2.625v.438h.438v-.438h.875v-1.75z" fill="#d1cdd5"/>
	<path d="M6.125 3.938V3.5h-1.75v-.437h-1.75v.438H.875v.438H.438v1.313h.438v.438h1.75v.438h.438v.438h.875v-.438h.438V5.69h1.75v-.438h.438V3.938z" fill="#57595f"/>
	<path d="M3.938 0h-.875v.438h.875zm-.875.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438zm-1.313 0h-.438v.438h.438zM2.625.875h-.437v.438h.438zM2.188.438h-.875v.438h.875zm-1.313.875H.438v1.75h.438zm.438-.438H.875v.438h.438zM.875 3.5H.438v.438h.438zm-.437.438H0v1.313h.438zm.438 1.313H.438v.438h.438zm1.75.438H.875v.438h1.75zm.438.438h-.439v.438h.438zm.875.438h-.876v.438h.875zm.438-.438h-.439v.438h.438zm1.75-.438h-1.75v.438h1.75zm.438-.438h-.438v.438h.438zm.438-1.313h-.438v1.313h.438zM6.565 3.5h-.438v.438h.438zm0-2.188h-.438v1.75h.438zM2.188 3.5H1.75v.438h.438zm.438-.438h-.438V3.5h.438zm1.75-.438H2.625v.438h1.75zm.438.438h-.438V3.5h.438zm.438.438h-.438v.438h.438zm.438-.438h-.438V3.5h.875v-.437zm-4.377.001H.875v.438h.875v-.438z" fill="#000"/>
	<path d="M.875 4.813H.438v.438h.438zm.438.438H.875v.438h.438zm1.75.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm-.438.438h-.875v.438h.875zm2.188-.875h-.438v.438h.438zm.438-1.313h-.438v1.313h.438z" fill="#35363a"/>
	<path d="M1.313 2.625H.875v.438h.438zm.875.438H1.75v.438h.438zm3.063 0h-.438v.438h.438zm-2.626-.438h-.437v.438h.438zm2.188 0h-.438v.438h.438z" fill="#847d8b"/>
	<path d="M5.25 3.063h-.438v.438h.438zm-.875-.875h-1.75v.438h1.75zm1.75-.438h-.438v1.313h.438z" fill="#847d8b"/>
	<path d="M1.75 1.75h-.437v.438h.438zm-.437-.437H.875v.438h.438zm.875-.438h-.875v.438h.875zm.875 0h-.438v.438h.438zm.875-.438h-.875v.438h.875zm.438.438h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M.875 3.938H.438v.438h.438zm.438-.438H.875v.438h.438zm1.313 0h-.438v.438h.438zm1.75-.438H2.625V3.5h1.75zm.875.875h-.438v.438h.438zm.875-.438h-.875v.438h.875z" fill="#d8d8d8"/>
`;function as(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Yi}
	</svg>`}var ea=T`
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
`;function rs(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ea}
	</svg>`}var ta=T`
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
`;function os(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ta}
	</svg>`}var sa=T`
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
`;function hs(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${sa}
	</svg>`}var ia=T`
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
`;function ls(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ia}
	</svg>`}var aa=T`
	<path d="M5.688 2.625v-.437H5.25V1.75h-.438v-.437h-.438V.875h-.436V.438h-.875v.438h-.438v.438h-.437v.438H1.75v.438h-.437v.438H.875v.875H.438v2.188h.438v.438h.875v.438h3.5v-.438h.875v-.438h.438V3.5h-.438v-.875z" fill="#0abbff"/>
	<path d="M3.063 0v.438h.875V0zm-.438.438v.438h.438V.438zm1.313 0v.438h.438V.438zm.438.438v.438h.438V.875zm.438.438v.438h.438v-.439zm.438.438v.438h.438v-.44zm.438.438v.438h.438v-.44zm.438.438v.875h.438v-.878zm-5.69-.003V3.5h.438v-.875zM0 3.5v2.188h.438V3.5zm6.563 0v2.188h.438V3.5zM2.188.875v.438h.438V.875zm-.438.438v.438h.438v-.438zm-.437.437v.438h.438V1.75zm-.438.438v.438h.438v-.438zm-.438 3.5v.438h.438v-.438zm5.688 0v.438h.438v-.438zm-4.375.875v.438h3.5v-.438z" fill="#000"/>
	<path d="M1.75 6.125v.438h3.5v-.438z" fill="#4282d8"/>
	<path d="M.875 6.125v.438h.875v-.438zm5.25.438v-.438H5.25v.438z" fill="#000"/>
	<path d="M3.063.438v.438h.875V.438z" fill="#fff"/>
	<path opacity=".5" d="M4.813 3.5v-.437h-.438v-.438h-.437v-.437h-.875v.438h-.438v.438h-.437v.438H1.75v1.313h.438v.438h2.625v-.438h.438V3.5z" fill="#fff"/>
	<path d="M2.625.875v.438h.438V.875zm-.437.438v.438h.438v-.438zm.438.438v.438h.438V1.75zM1.75 1.75v.438h.438V1.75zm-.437.438v.438h.438v-.438zm-.438.437V3.5h.438v-.875zM.438 3.5v.875h.438V3.5z" fill="#fff"/>
	<path d="M5.25 2.188v.438h.438v-.438zm.438.438v.875h.438v-.876zm.438.875v1.75h-.438v.438H5.25v.438h.875v-.438h.438V3.5zM.875 6.125h.875v-.438H.875z" fill="#4282d8"/>
`;function ns(e={}){return l`<svg
		${A(e)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${aa}
	</svg>`}var ra=globalThis.$discordMessage??{};function ht(){return ra}var ks={blue:"https://cdn.discordapp.com/embed/avatars/0.png",gray:"https://cdn.discordapp.com/embed/avatars/1.png",green:"https://cdn.discordapp.com/embed/avatars/2.png",orange:"https://cdn.discordapp.com/embed/avatars/3.png",red:"https://cdn.discordapp.com/embed/avatars/4.png",pink:"https://cdn.discordapp.com/embed/avatars/5.png"},Cs=ht().avatars??{},Te=Object.assign(ks,Cs,{default:ks[Cs.default]??Cs.default??ks.blue}),lt=ht().profiles??{},ui=ht().defaultTheme==="light"?"light":"dark",gi=ht().defaultMode==="compact"?"compact":"cozy",zi=ht().defaultBackground==="none"?"none":"discord",_i=new Map([["heart",Gt()],["crystal",Lt()],["diamond",Ft()],["explosion",qt()],["flame",Zt()],["flower",Wt()],["key",Kt()],["leaf",Jt()],["lightning",Qt()],["magic",Xt()],["moon",Yt()],["mushroom",es()],["mythical",ts()],["ornament",ss()],["plasma",is()],["rock",as()],["shell",rs()],["skull",os()],["sun",hs()],["sword",ls()],["water",ns()]]);var oa=T`
	<path
		fill="currentColor"
		d="M18.91 12.98a5.45 5.45 0 0 1 2.18 6.2c-.1.33-.09.68.1.96l.83 1.32a1 1 0 0 1-.84 1.54h-5.5A5.6 5.6 0 0 1 10 17.5a5.6 5.6 0 0 1 5.68-5.5c1.2 0 2.32.36 3.23.98Z"
	/>
	<path
		fill="currentColor"
		d="M19.24 10.86c.32.16.72-.02.74-.38L20 10c0-4.42-4.03-8-9-8s-9 3.58-9 8c0 1.5.47 2.91 1.28 4.11.14.21.12.49-.06.67l-1.51 1.51A1 1 0 0 0 2.4 18h5.1a.5.5 0 0 0 .49-.5c0-4.2 3.5-7.5 7.68-7.5 1.28 0 2.5.3 3.56.86Z"
	/>
`;function Ts(e={}){return l`<svg
		${A(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 20 20"
		xmlns="http://www.w3.org/2000/svg"
	>
		${oa}
	</svg>`}var ha=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M10.99 3.16A1 1 0 1 0 9 2.84L8.15 8H4a1 1 0 0 0 0 2h3.82l-.67 4H3a1 1 0 1 0 0 2h3.82l-.8 4.84a1 1 0 0 0 1.97.32L8.85 16h4.97l-.8 4.84a1 1 0 0 0 1.97.32l.86-5.16H20a1 1 0 1 0 0-2h-3.82l.67-4H21a1 1 0 1 0 0-2h-3.82l.8-4.84a1 1 0 1 0-1.97-.32L15.15 8h-4.97l.8-4.84ZM14.15 14l.67-4H9.85l-.67 4h4.97Z"
	/>
`;function As(e={}){return l`<svg
		${A(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ha}
	</svg>`}var la=T`
	<path
		fill="currentColor"
		d="M12 2.81a1 1 0 0 1 0-1.41l.36-.36a1 1 0 0 1 1.41 0l9.2 9.2a1 1 0 0 1 0 1.4l-.7.7a1 1 0 0 1-1.3.13l-9.54-6.72a1 1 0 0 1-.08-1.58l1-1L12 2.8ZM12 21.2a1 1 0 0 1 0 1.41l-.35.35a1 1 0 0 1-1.41 0l-9.2-9.19a1 1 0 0 1 0-1.41l.7-.7a1 1 0 0 1 1.3-.12l9.54 6.72a1 1 0 0 1 .07 1.58l-1 1 .35.36ZM15.66 16.8a1 1 0 0 1-1.38.28l-8.49-5.66A1 1 0 1 1 6.9 9.76l8.49 5.65a1 1 0 0 1 .27 1.39ZM17.1 14.25a1 1 0 1 0 1.11-1.66L9.73 6.93a1 1 0 0 0-1.11 1.66l8.49 5.66Z"
	/>
`;function Vs(e={}){return l`<svg
		${A(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${la}
	</svg>`}var na=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M6 9h1V6a5 5 0 0 1 10 0v3h1a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3Zm9-3v3H9V6a3 3 0 1 1 6 0Zm-1 8a2 2 0 0 1-1 1.73V18a1 1 0 1 1-2 0v-2.27A2 2 0 1 1 14 14Z"
	/>
`;function Es(e={}){return l`<svg
		${A(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${na}
	</svg>`}var ca=T`
	<path
		fill="currentColor"
		d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM15.1 20.75c-.58.14-1.1-.33-1.1-.92v-.03c0-.5.37-.92.85-1.05a7 7 0 0 0 0-13.5A1.11 1.11 0 0 1 14 4.2v-.03c0-.6.52-1.06 1.1-.92a9 9 0 0 1 0 17.5Z"
	/>
	<path
		fill="currentColor"
		d="M15.16 16.51c-.57.28-1.16-.2-1.16-.83v-.14c0-.43.28-.8.63-1.02a3 3 0 0 0 0-5.04c-.35-.23-.63-.6-.63-1.02v-.14c0-.63.59-1.1 1.16-.83a5 5 0 0 1 0 9.02Z"
	/>
`;function js(e={}){return l`<svg
		${A(e)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ca}
	</svg>`}var vt=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},Ae=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},we=zt("light-theme"),Ve=zt("compact-mode"),Is=zt("no-background"),_3=(()=>{let e=[te("discord-messages")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[];var J=class extends a{static{t=this}static{let E=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[xt({context:we}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],b=[xt({context:Is}),f({type:Boolean,reflect:!0,attribute:"no-background"})],o=[xt({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],x=[f({reflect:!0,attribute:"channel-type"})],g=[f({reflect:!0,attribute:"channel-name"})],vt(this,null,d,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(k)=>("lightTheme"in k),get:(k)=>k.lightTheme,set:(k,G)=>{k.lightTheme=G}},metadata:E},r,n),vt(this,null,b,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(k)=>("noBackground"in k),get:(k)=>k.noBackground,set:(k,G)=>{k.noBackground=G}},metadata:E},z,h),vt(this,null,o,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(k)=>("compactMode"in k),get:(k)=>k.compactMode,set:(k,G)=>{k.compactMode=G}},metadata:E},w,_),vt(this,null,x,{kind:"accessor",name:"channelType",static:!1,private:!1,access:{has:(k)=>("channelType"in k),get:(k)=>k.channelType,set:(k,G)=>{k.channelType=G}},metadata:E},p,m),vt(this,null,g,{kind:"accessor",name:"channelName",static:!1,private:!1,access:{has:(k)=>("channelName"in k),get:(k)=>k.channelName,set:(k,G)=>{k.channelName=G}},metadata:E},N,U),vt(null,s={value:t},e,{kind:"class",name:t.name,metadata:E},null,i),J=t=s.value,E)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:E})}static styles=Y`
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
	`;#e=Ae(this,r,!1);get lightTheme(){return this.#e}set lightTheme(E){this.#e=E}#t=(Ae(this,n),Ae(this,z,!1));get noBackground(){return this.#t}set noBackground(E){this.#t=E}#s=(Ae(this,h),Ae(this,w,!1));get compactMode(){return this.#s}set compactMode(E){this.#s=E}#i=(Ae(this,_),Ae(this,p,void 0));get channelType(){return this.#i}set channelType(E){this.#i=E}#a=(Ae(this,m),Ae(this,N,void 0));get channelName(){return this.#a}set channelName(E){this.#a=E}connectedCallback(){if(super.connectedCallback(),this.lightTheme||ui==="light"&&this.lightTheme)this.lightTheme=!0;if(this.compactMode||gi==="compact"&&this.compactMode)this.compactMode=!0;if(this.noBackground||zi==="none"&&this.noBackground)this.noBackground=!0}render(){let E;switch(this.channelType){case"text":E=l`${As()}`;break;case"voice":E=l`${js()}`;break;case"locked":E=l`${Es()}`;break;case"thread":E=l`${Vs()}`;break;case"forum":E=l`${Ts()}`;break}return l`
			${I(this.channelType&&this.channelName,()=>l`<div class="discord-channel-header">
						<div class="discord-channel-icon">${E}</div>
						<div class="discord-channel-name">${this.channelName}</div>
					</div>`)}
			<slot></slot>
		`}constructor(){super(...arguments);Ae(this,U)}static{Ae(t,i)}};return J=t})();var Se=rt(class extends ot{constructor(e){if(super(e),e.type!==mt.ATTRIBUTE||e.name!=="class"||e.strings?.length>2)throw Error("`classMap()` can only be used in the `class` attribute and must be the only part in the attribute.")}render(e){return" "+Object.keys(e).filter((s)=>e[s]).join(" ")+" "}update(e,[s]){if(this.st===void 0){this.st=new Set,e.strings!==void 0&&(this.nt=new Set(e.strings.join(" ").split(/\s/).filter((t)=>t!=="")));for(let t in s)s[t]&&!this.nt?.has(t)&&this.st.add(t);return this.render(s)}let i=e.element.classList;for(let t of this.st)t in s||(i.remove(t),this.st.delete(t));for(let t in s){let a=!!s[t];a===this.st.has(t)||this.nt?.has(t)||(a?(i.add(t),this.st.add(t)):(i.remove(t),this.st.delete(t)))}return Ce}});var W=(e)=>e??ae;class Ss extends Error{constructor(e){super(e);this.name="DiscordComponentsError"}}var da=new Intl.DateTimeFormat("en-US",{day:"2-digit",month:"2-digit",year:"numeric"}),ma=new Intl.DateTimeFormat("en-US",{hour12:!0,hour:"2-digit",minute:"2-digit"}),va=new Intl.DateTimeFormat("en-US",{hour12:!1,hour:"2-digit",minute:"2-digit"}),fa=(e)=>{if(!(e instanceof Date))return e;return da.format(e)},pa=(e,s=!1)=>{if(!(e instanceof Date))return e;if(s)return va.format(e);return ma.format(e)};function ft(e,s=!1,i=!1){if(!(e instanceof Date)&&typeof e!=="string")throw TypeError("Timestamp prop must be a Date object or a string.");return s?pa(e,i):fa(e)}var ua=/(?:<(?<animated>a)?:(?<name>\w{2,32}):)?(?<id>\d{17,21})>?/;function cs(e){let s=ht().emojis?.[e];if(s)return s;let i=ua.exec(e);if(i?.groups){let{name:t,id:a,animated:d}=i.groups;return{name:t,url:`https://cdn.discordapp.com/emojis/${a}.${d?"gif":"png"}`}}return}function ds(e){if(!e)return;return _i.get(e)??e}var ga=T`
	<path d="M7.4,11.17,4,8.62,5,7.26l2,1.53L10.64,4l1.36,1Z" fill="currentColor" />
`;function Ee(e={}){return l`<svg
		${A(e)}
		class="discord-application-tag-verified"
		aria-label="Verified App"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 16 15.2"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ga}
	</svg>`}var Ds=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},Tt=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},L3=(()=>{let e=[te("discord-verified-author-tag")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[];var o=class extends a{static{t=this}static{let w=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f({type:Boolean})],b=[oe({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],Ds(this,null,d,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(_)=>("verified"in _),get:(_)=>_.verified,set:(_,x)=>{_.verified=x}},metadata:w},r,n),Ds(this,null,b,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(_)=>("compactMode"in _),get:(_)=>_.compactMode,set:(_,x)=>{_.compactMode=x}},metadata:w},z,h),Ds(null,s={value:t},e,{kind:"class",name:t.name,metadata:w},null,i),o=t=s.value,w)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:w})}static styles=Y`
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
	`;#e=Tt(this,r,!1);get verified(){return this.#e}set verified(w){this.#e=w}#t=(Tt(this,n),Tt(this,z,!1));get compactMode(){return this.#t}set compactMode(w){this.#t=w}render(){return l`${I(this.verified,()=>Ee())}App`}constructor(){super(...arguments);Tt(this,h)}static{Tt(t,i)}};return o=t})();var bi="important",za=" !"+bi,je=rt(class extends ot{constructor(e){if(super(e),e.type!==mt.ATTRIBUTE||e.name!=="style"||e.strings?.length>2)throw Error("The `styleMap` directive must be used in the `style` attribute and must be the only part in the attribute.")}render(e){return Object.keys(e).reduce((s,i)=>{let t=e[i];return t==null?s:s+`${i=i.includes("-")?i:i.replace(/(?:^(webkit|moz|ms|o)|)(?=[A-Z])/g,"-$&").toLowerCase()}:${t};`},"")}update(e,[s]){let{style:i}=e.element;if(this.ft===void 0)return this.ft=new Set(Object.keys(s)),this.render(s);for(let t of this.ft)s[t]==null&&(this.ft.delete(t),t.includes("-")?i.removeProperty(t):i[t]=null);for(let t in s){let a=s[t];if(a!=null){this.ft.add(t);let d=typeof a=="string"&&a.endsWith(za);t.includes("-")||d?i.setProperty(t,d?a.slice(0,-11):a,d?bi:""):i[t]=a}}return Ce}});var Me=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},ee=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},ll=(()=>{let e=[te("discord-author-info")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[],G,L=[],O=[],X,le=[],ne=[],ce,de=[],me=[],ve,fe=[],pe=[],ue,ge=[],ze=[],_e,be=[],xe=[],ye,B=[],M=[];var q=class extends a{static{t=this}static{let S=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f()],b=[f({type:Boolean})],o=[f({type:Boolean})],x=[f({type:Boolean,attribute:"official-app"})],g=[f({type:Boolean})],J=[f({attribute:"role-color"})],G=[f({attribute:"role-icon"})],X=[f({attribute:"role-name"})],ce=[f({attribute:"clan-icon"})],ve=[f({attribute:"clan-tag"})],ue=[f({type:Boolean})],_e=[oe({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],ye=[oe({context:we}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],Me(this,null,d,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(y)=>("author"in y),get:(y)=>y.author,set:(y,Z)=>{y.author=Z}},metadata:S},r,n),Me(this,null,b,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(y)=>("bot"in y),get:(y)=>y.bot,set:(y,Z)=>{y.bot=Z}},metadata:S},z,h),Me(this,null,o,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(y)=>("server"in y),get:(y)=>y.server,set:(y,Z)=>{y.server=Z}},metadata:S},w,_),Me(this,null,x,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(y)=>("officialApp"in y),get:(y)=>y.officialApp,set:(y,Z)=>{y.officialApp=Z}},metadata:S},p,m),Me(this,null,g,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(y)=>("op"in y),get:(y)=>y.op,set:(y,Z)=>{y.op=Z}},metadata:S},N,U),Me(this,null,J,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(y)=>("roleColor"in y),get:(y)=>y.roleColor,set:(y,Z)=>{y.roleColor=Z}},metadata:S},E,k),Me(this,null,G,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(y)=>("roleIcon"in y),get:(y)=>y.roleIcon,set:(y,Z)=>{y.roleIcon=Z}},metadata:S},L,O),Me(this,null,X,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(y)=>("roleName"in y),get:(y)=>y.roleName,set:(y,Z)=>{y.roleName=Z}},metadata:S},le,ne),Me(this,null,ce,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(y)=>("clanIcon"in y),get:(y)=>y.clanIcon,set:(y,Z)=>{y.clanIcon=Z}},metadata:S},de,me),Me(this,null,ve,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(y)=>("clanTag"in y),get:(y)=>y.clanTag,set:(y,Z)=>{y.clanTag=Z}},metadata:S},fe,pe),Me(this,null,ue,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(y)=>("verified"in y),get:(y)=>y.verified,set:(y,Z)=>{y.verified=Z}},metadata:S},ge,ze),Me(this,null,_e,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(y)=>("compactMode"in y),get:(y)=>y.compactMode,set:(y,Z)=>{y.compactMode=Z}},metadata:S},be,xe),Me(this,null,ye,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,Z)=>{y.lightTheme=Z}},metadata:S},B,M),Me(null,s={value:t},e,{kind:"class",name:t.name,metadata:S},null,i),q=t=s.value,S)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:S})}static styles=Y`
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
	`;#e=ee(this,r,void 0);get author(){return this.#e}set author(S){this.#e=S}#t=(ee(this,n),ee(this,z,!1));get bot(){return this.#t}set bot(S){this.#t=S}#s=(ee(this,h),ee(this,w,!1));get server(){return this.#s}set server(S){this.#s=S}#i=(ee(this,_),ee(this,p,!1));get officialApp(){return this.#i}set officialApp(S){this.#i=S}#a=(ee(this,m),ee(this,N,!1));get op(){return this.#a}set op(S){this.#a=S}#r=(ee(this,U),ee(this,E,void 0));get roleColor(){return this.#r}set roleColor(S){this.#r=S}#o=(ee(this,k),ee(this,L,void 0));get roleIcon(){return this.#o}set roleIcon(S){this.#o=S}#h=(ee(this,O),ee(this,le,void 0));get roleName(){return this.#h}set roleName(S){this.#h=S}#l=(ee(this,ne),ee(this,de,void 0));get clanIcon(){return this.#l}set clanIcon(S){this.#l=S}#n=(ee(this,me),ee(this,fe,void 0));get clanTag(){return this.#n}set clanTag(S){this.#n=S}#c=(ee(this,pe),ee(this,ge,!1));get verified(){return this.#c}set verified(S){this.#c=S}#d=(ee(this,ze),ee(this,be,!1));get compactMode(){return this.#d}set compactMode(S){this.#d=S}#m=(ee(this,xe),ee(this,B,!1));get lightTheme(){return this.#m}set lightTheme(S){this.#m=S}render(){let S=ds(this.clanIcon),y=this.clanTag?.slice(0,4);return l`${I(this.compactMode,()=>null,()=>l`<span class="discord-author-username" style="${je({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${I(this.roleIcon&&!this.compactMode,()=>l`<img
					class="discord-author-role-icon"
					src=${W(this.roleIcon)}
					height="20"
					width="20"
					alt=${W(this.roleName)}
					draggable="false"
				/>`)}
		${I(this.bot&&!this.server&&!this.officialApp,()=>l`<discord-verified-author-tag .verified=${this.verified}></discord-verified-author-tag>`)}
		${I(this.server&&!this.bot&&!this.officialApp,()=>l`<span class="discord-application-tag">Server</span>`)}
		${I(this.officialApp&&!this.server&&!this.bot,()=>l`<span class="discord-official-application">${Ee()}OFFICIAL</span>`)}
		${I(this.op,()=>l`<span class="discord-application-tag discord-application-tag-op">OP</span>`)}
		${I(this.compactMode,()=>l`<span class="discord-author-username" style="${je({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${I(this.clanIcon&&this.clanTag&&this.clanTag?.length>0,()=>l`
				<span class="discord-clan-tag">
					${S==="string"?l`<img srcset=${W(S)} alt=${W(y)} width="12" height="12" draggable="false" />`:S}
					<span>${y}</span>
				</span>
			`)} `}constructor(){super(...arguments);ee(this,M)}static{ee(t,i)}};return q=t})();var _a=T`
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
`;function Bs(e={}){return l`<svg
		${A(e)}
		class="discord-message-ephemeral-icon"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${_a}
	</svg>`}var se=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},R=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},wl=(()=>{let e=[te("discord-message")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[],G,L=[],O=[],X,le=[],ne=[],ce,de=[],me=[],ve,fe=[],pe=[],ue,ge=[],ze=[],_e,be=[],xe=[],ye,B=[],M=[],q,S=[],y=[],Z,Ue=[],Re=[],Pe,Ne=[],Le=[],Fe,qe=[],Ze=[],We,Ge=[],Ke=[],Je,j=[],u=[],D,De=[],Qe=[],Ye,V=[],v=[],P,jt=[],ut=[],He,It=[],Ls=[],Fs,qs=[],Zs=[];var Ws=class extends a{static{t=this}static{let H=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f()],b=[f()],o=[f()],x=[f({type:Boolean})],g=[f({type:Boolean})],J=[f({type:Boolean,attribute:"official-app"})],G=[f({type:Boolean})],X=[f({type:Boolean})],ce=[f({type:Boolean})],ve=[f({attribute:"role-color"})],ue=[f({attribute:"role-icon"})],_e=[f({attribute:"role-name"})],ye=[f({attribute:"clan-icon"})],q=[f({attribute:"clan-tag"})],Z=[f({type:Boolean,reflect:!0})],Pe=[f({type:Boolean,reflect:!0})],Fe=[f({type:String,converter:(c)=>ft(c,!1,!1),attribute:!0})],We=[f({type:Boolean,attribute:"twenty-four"})],Je=[f({type:Boolean,attribute:"message-body-only"})],D=[oe({context:we}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],Ye=[oe({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],P=[oe({context:Is}),f({type:Boolean,reflect:!0,attribute:"no-background"})],He=[f({type:Boolean,reflect:!0,attribute:"has-thread"})],Fs=[f({reflect:!1,attribute:"dismiss-message-clicked"})],se(this,null,d,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(c)=>("profile"in c),get:(c)=>c.profile,set:(c,C)=>{c.profile=C}},metadata:H},r,n),se(this,null,b,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(c)=>("author"in c),get:(c)=>c.author,set:(c,C)=>{c.author=C}},metadata:H},z,h),se(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(c)=>("avatar"in c),get:(c)=>c.avatar,set:(c,C)=>{c.avatar=C}},metadata:H},w,_),se(this,null,x,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(c)=>("bot"in c),get:(c)=>c.bot,set:(c,C)=>{c.bot=C}},metadata:H},p,m),se(this,null,g,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(c)=>("server"in c),get:(c)=>c.server,set:(c,C)=>{c.server=C}},metadata:H},N,U),se(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(c)=>("officialApp"in c),get:(c)=>c.officialApp,set:(c,C)=>{c.officialApp=C}},metadata:H},E,k),se(this,null,G,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(c)=>("verified"in c),get:(c)=>c.verified,set:(c,C)=>{c.verified=C}},metadata:H},L,O),se(this,null,X,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(c)=>("op"in c),get:(c)=>c.op,set:(c,C)=>{c.op=C}},metadata:H},le,ne),se(this,null,ce,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(c)=>("edited"in c),get:(c)=>c.edited,set:(c,C)=>{c.edited=C}},metadata:H},de,me),se(this,null,ve,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(c)=>("roleColor"in c),get:(c)=>c.roleColor,set:(c,C)=>{c.roleColor=C}},metadata:H},fe,pe),se(this,null,ue,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(c)=>("roleIcon"in c),get:(c)=>c.roleIcon,set:(c,C)=>{c.roleIcon=C}},metadata:H},ge,ze),se(this,null,_e,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(c)=>("roleName"in c),get:(c)=>c.roleName,set:(c,C)=>{c.roleName=C}},metadata:H},be,xe),se(this,null,ye,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(c)=>("clanIcon"in c),get:(c)=>c.clanIcon,set:(c,C)=>{c.clanIcon=C}},metadata:H},B,M),se(this,null,q,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(c)=>("clanTag"in c),get:(c)=>c.clanTag,set:(c,C)=>{c.clanTag=C}},metadata:H},S,y),se(this,null,Z,{kind:"accessor",name:"highlight",static:!1,private:!1,access:{has:(c)=>("highlight"in c),get:(c)=>c.highlight,set:(c,C)=>{c.highlight=C}},metadata:H},Ue,Re),se(this,null,Pe,{kind:"accessor",name:"ephemeral",static:!1,private:!1,access:{has:(c)=>("ephemeral"in c),get:(c)=>c.ephemeral,set:(c,C)=>{c.ephemeral=C}},metadata:H},Ne,Le),se(this,null,Fe,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(c)=>("timestamp"in c),get:(c)=>c.timestamp,set:(c,C)=>{c.timestamp=C}},metadata:H},qe,Ze),se(this,null,We,{kind:"accessor",name:"twentyFour",static:!1,private:!1,access:{has:(c)=>("twentyFour"in c),get:(c)=>c.twentyFour,set:(c,C)=>{c.twentyFour=C}},metadata:H},Ge,Ke),se(this,null,Je,{kind:"accessor",name:"messageBodyOnly",static:!1,private:!1,access:{has:(c)=>("messageBodyOnly"in c),get:(c)=>c.messageBodyOnly,set:(c,C)=>{c.messageBodyOnly=C}},metadata:H},j,u),se(this,null,D,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(c)=>("lightTheme"in c),get:(c)=>c.lightTheme,set:(c,C)=>{c.lightTheme=C}},metadata:H},De,Qe),se(this,null,Ye,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(c)=>("compactMode"in c),get:(c)=>c.compactMode,set:(c,C)=>{c.compactMode=C}},metadata:H},V,v),se(this,null,P,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(c)=>("noBackground"in c),get:(c)=>c.noBackground,set:(c,C)=>{c.noBackground=C}},metadata:H},jt,ut),se(this,null,He,{kind:"accessor",name:"hasThread",static:!1,private:!1,access:{has:(c)=>("hasThread"in c),get:(c)=>c.hasThread,set:(c,C)=>{c.hasThread=C}},metadata:H},It,Ls),se(this,null,Fs,{kind:"accessor",name:"dismissMessageClicked",static:!1,private:!1,access:{has:(c)=>("dismissMessageClicked"in c),get:(c)=>c.dismissMessageClicked,set:(c,C)=>{c.dismissMessageClicked=C}},metadata:H},qs,Zs),se(null,s={value:t},e,{kind:"class",name:t.name,metadata:H},null,i),Ws=t=s.value,H)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:H})}static styles=Y`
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
	`;#e=R(this,r,void 0);get profile(){return this.#e}set profile(H){this.#e=H}#t=(R(this,n),R(this,z,"User"));get author(){return this.#t}set author(H){this.#t=H}#s=(R(this,h),R(this,w,void 0));get avatar(){return this.#s}set avatar(H){this.#s=H}#i=(R(this,_),R(this,p,!1));get bot(){return this.#i}set bot(H){this.#i=H}#a=(R(this,m),R(this,N,!1));get server(){return this.#a}set server(H){this.#a=H}#r=(R(this,U),R(this,E,!1));get officialApp(){return this.#r}set officialApp(H){this.#r=H}#o=(R(this,k),R(this,L,!1));get verified(){return this.#o}set verified(H){this.#o=H}#h=(R(this,O),R(this,le,!1));get op(){return this.#h}set op(H){this.#h=H}#l=(R(this,ne),R(this,de,!1));get edited(){return this.#l}set edited(H){this.#l=H}#n=(R(this,me),R(this,fe,void 0));get roleColor(){return this.#n}set roleColor(H){this.#n=H}#c=(R(this,pe),R(this,ge,void 0));get roleIcon(){return this.#c}set roleIcon(H){this.#c=H}#d=(R(this,ze),R(this,be,void 0));get roleName(){return this.#d}set roleName(H){this.#d=H}#m=(R(this,xe),R(this,B,void 0));get clanIcon(){return this.#m}set clanIcon(H){this.#m=H}#v=(R(this,M),R(this,S,void 0));get clanTag(){return this.#v}set clanTag(H){this.#v=H}#f=(R(this,y),R(this,Ue,!1));get highlight(){return this.#f}set highlight(H){this.#f=H}#p=(R(this,Re),R(this,Ne,!1));get ephemeral(){return this.#p}set ephemeral(H){this.#p=H}#u=(R(this,Le),R(this,qe,new Date));get timestamp(){return this.#u}set timestamp(H){this.#u=H}#g=(R(this,Ze),R(this,Ge,!1));get twentyFour(){return this.#g}set twentyFour(H){this.#g=H}#z=(R(this,Ke),R(this,j,!1));get messageBodyOnly(){return this.#z}set messageBodyOnly(H){this.#z=H}#_=(R(this,u),R(this,De,!1));get lightTheme(){return this.#_}set lightTheme(H){this.#_=H}#b=(R(this,Qe),R(this,V,!1));get compactMode(){return this.#b}set compactMode(H){this.#b=H}#x=(R(this,v),R(this,jt,!1));get noBackground(){return this.#x}set noBackground(H){this.#x=H}#y=(R(this,ut),R(this,It,!1));get hasThread(){return this.#y}set hasThread(H){this.#y=H}#M=(R(this,Ls),R(this,qs,()=>{}));get dismissMessageClicked(){return this.#M}set dismissMessageClicked(H){this.#M=H}willUpdate(){this.hasThread=Array.from(this.children).some((H)=>H.tagName.toLowerCase()==="discord-thread"),this.highlight=this.highlight||Array.from(this.children).some((H)=>H.tagName.toLowerCase()==="discord-mention"&&H.hasAttribute("highlight")&&(H.type==="user"||H.type==="role"))}handleSpaceToDismissMessage(H){if(H.code==="Space")H.preventDefault(),H.stopPropagation(),this.dismissMessageClicked?.()}render(){let H={author:this.author,bot:this.bot,officialApp:this.officialApp,verified:this.verified,server:this.server,op:this.op,roleColor:this.roleColor,roleIcon:this.roleIcon,clanIcon:this.clanIcon,clanTag:this.clanTag,roleName:this.roleName},c=this.profile!==void 0&&Reflect.get(lt,this.profile)||{},C={...H,...c,avatar:this.resolveAvatar(c.avatar??this.avatar)},gt=ft(this.timestamp,this.compactMode,this.twentyFour)??void 0;return l`
			<slot name="reply"></slot>
			<div
				class=${Se({"discord-message-inner":!0,"discord-message-inner-center":this.messageBodyOnly})}
			>
				${I(this.compactMode&&!this.messageBodyOnly,()=>l`<time datetime="${W(gt)}" class="discord-message-timestamp">${gt}</time>`,()=>null)}
				${I(this.messageBodyOnly,()=>l`<time
							datetime="${W(gt)}"
							class=${Se({"discord-message-timestamp":!0,"discord-message-timestamp-hover":!0,"discord-message-body-only-indent":!this.compactMode})}
						></time>`,()=>null)}
				${I(this.compactMode||this.messageBodyOnly,()=>null,()=>l`<div class="discord-author-avatar">
							<img src="${W(C.avatar)}" alt="${W(C.author)}" />
						</div>`)}

				<div class="discord-message-content">
					${I(this.compactMode||this.messageBodyOnly,()=>null,()=>l`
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
							><time datetime="${W(gt)}" class="discord-message-timestamp">${gt}</time>
						`)}
					<div class="discord-message-body">
						${I(this.compactMode,()=>l`<discord-author-info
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
						${I(this.edited,()=>l`<span class="discord-message-edited">(edited)</span>`,()=>null)}
					</div>
					<div class="discord-message-compact-indent">
						<slot name="attachments"></slot>
						<slot name="embeds"></slot>
						<slot name="components"></slot>
						<slot name="reactions"></slot>
						<slot name="thread"></slot>
						${I(this.ephemeral,()=>l`
								<div class="discord-message-ephemeral">
									${Bs()} Only you can see this •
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
		`}resolveAvatar(H){return H===void 0?Te.default:Te[H]??H??Te.default}constructor(){super(...arguments);R(this,Zs)}static{R(t,i)}};return Ws=t})();var pt=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},Ie=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},jl=(()=>{let e=[te("discord-custom-emoji")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[];var J=class extends a{static{t=this}static{let E=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f()],b=[f()],o=[f({attribute:!1})],x=[f({type:Boolean,attribute:"embed-emoji"})],g=[f({type:Boolean,attribute:"jumbo"})],pt(this,null,d,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(k)=>("name"in k),get:(k)=>k.name,set:(k,G)=>{k.name=G}},metadata:E},r,n),pt(this,null,b,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(k)=>("url"in k),get:(k)=>k.url,set:(k,G)=>{k.url=G}},metadata:E},z,h),pt(this,null,o,{kind:"accessor",name:"customEmojisMap",static:!1,private:!1,access:{has:(k)=>("customEmojisMap"in k),get:(k)=>k.customEmojisMap,set:(k,G)=>{k.customEmojisMap=G}},metadata:E},w,_),pt(this,null,x,{kind:"accessor",name:"embedEmoji",static:!1,private:!1,access:{has:(k)=>("embedEmoji"in k),get:(k)=>k.embedEmoji,set:(k,G)=>{k.embedEmoji=G}},metadata:E},p,m),pt(this,null,g,{kind:"accessor",name:"jumbo",static:!1,private:!1,access:{has:(k)=>("jumbo"in k),get:(k)=>k.jumbo,set:(k,G)=>{k.jumbo=G}},metadata:E},N,U),pt(null,s={value:t},e,{kind:"class",name:t.name,metadata:E},null,i),J=t=s.value,E)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:E})}static styles=Y`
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
	`;#e=Ie(this,r,void 0);get name(){return this.#e}set name(E){this.#e=E}#t=(Ie(this,n),Ie(this,z,void 0));get url(){return this.#t}set url(E){this.#t=E}#s=(Ie(this,h),Ie(this,w,{}));get customEmojisMap(){return this.#s}set customEmojisMap(E){this.#s=E}#i=(Ie(this,_),Ie(this,p,void 0));get embedEmoji(){return this.#i}set embedEmoji(E){this.#i=E}#a=(Ie(this,m),Ie(this,N,void 0));get jumbo(){return this.#a}set jumbo(E){this.#a=E}willUpdate(){if(!this.url&&Boolean(this.name)){let E=cs(this.name)??this.customEmojisMap[this.name];if(E)this.url??=E.url??"",this.embedEmoji??=E.embedEmoji??!1}}render(){let E=`:${this.name}:`;return l`<span
			class=${Se({"discord-embed-custom-emoji":this.embedEmoji,"discord-custom-emoji":!this.embedEmoji})}
			><img
				aria-label=${E}
				src=${W(this.url)}
				alt=${E}
				draggable="false"
				class=${Se({"discord-embed-custom-emoji-image":this.embedEmoji,"discord-custom-emoji-image":!this.embedEmoji,"discord-custom-jumbo-emoji-image":this.jumbo})}
		/></span> `}constructor(){super(...arguments);Ie(this,U)}static{Ie(t,i)}};return J=t})();var $e=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},ie=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},Zl=(()=>{let e=[te("discord-embed")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[],G,L=[],O=[],X,le=[],ne=[],ce,de=[],me=[],ve,fe=[],pe=[],ue,ge=[],ze=[],_e,be=[],xe=[];var ye=class extends a{static{t=this}static{let B=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f()],b=[f({attribute:"author-name"})],o=[f({attribute:"author-image"})],x=[f({attribute:"author-url"})],g=[f({attribute:"embed-title"})],J=[f({attribute:!1})],G=[f()],X=[f()],ce=[f()],ve=[f()],ue=[f()],_e=[oe({context:we,subscribe:!0}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],$e(this,null,d,{kind:"accessor",name:"color",static:!1,private:!1,access:{has:(M)=>("color"in M),get:(M)=>M.color,set:(M,q)=>{M.color=q}},metadata:B},r,n),$e(this,null,b,{kind:"accessor",name:"authorName",static:!1,private:!1,access:{has:(M)=>("authorName"in M),get:(M)=>M.authorName,set:(M,q)=>{M.authorName=q}},metadata:B},z,h),$e(this,null,o,{kind:"accessor",name:"authorImage",static:!1,private:!1,access:{has:(M)=>("authorImage"in M),get:(M)=>M.authorImage,set:(M,q)=>{M.authorImage=q}},metadata:B},w,_),$e(this,null,x,{kind:"accessor",name:"authorUrl",static:!1,private:!1,access:{has:(M)=>("authorUrl"in M),get:(M)=>M.authorUrl,set:(M,q)=>{M.authorUrl=q}},metadata:B},p,m),$e(this,null,g,{kind:"accessor",name:"embedTitle",static:!1,private:!1,access:{has:(M)=>("embedTitle"in M),get:(M)=>M.embedTitle,set:(M,q)=>{M.embedTitle=q}},metadata:B},N,U),$e(this,null,J,{kind:"accessor",name:"embedEmojisMap",static:!1,private:!1,access:{has:(M)=>("embedEmojisMap"in M),get:(M)=>M.embedEmojisMap,set:(M,q)=>{M.embedEmojisMap=q}},metadata:B},E,k),$e(this,null,G,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(M)=>("url"in M),get:(M)=>M.url,set:(M,q)=>{M.url=q}},metadata:B},L,O),$e(this,null,X,{kind:"accessor",name:"thumbnail",static:!1,private:!1,access:{has:(M)=>("thumbnail"in M),get:(M)=>M.thumbnail,set:(M,q)=>{M.thumbnail=q}},metadata:B},le,ne),$e(this,null,ce,{kind:"accessor",name:"image",static:!1,private:!1,access:{has:(M)=>("image"in M),get:(M)=>M.image,set:(M,q)=>{M.image=q}},metadata:B},de,me),$e(this,null,ve,{kind:"accessor",name:"video",static:!1,private:!1,access:{has:(M)=>("video"in M),get:(M)=>M.video,set:(M,q)=>{M.video=q}},metadata:B},fe,pe),$e(this,null,ue,{kind:"accessor",name:"provider",static:!1,private:!1,access:{has:(M)=>("provider"in M),get:(M)=>M.provider,set:(M,q)=>{M.provider=q}},metadata:B},ge,ze),$e(this,null,_e,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(M)=>("lightTheme"in M),get:(M)=>M.lightTheme,set:(M,q)=>{M.lightTheme=q}},metadata:B},be,xe),$e(null,s={value:t},e,{kind:"class",name:t.name,metadata:B},null,i),ye=t=s.value,B)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:B})}static styles=Y`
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
	`;#e=ie(this,r,void 0);get color(){return this.#e}set color(B){this.#e=B}#t=(ie(this,n),ie(this,z,void 0));get authorName(){return this.#t}set authorName(B){this.#t=B}#s=(ie(this,h),ie(this,w,void 0));get authorImage(){return this.#s}set authorImage(B){this.#s=B}#i=(ie(this,_),ie(this,p,void 0));get authorUrl(){return this.#i}set authorUrl(B){this.#i=B}#a=(ie(this,m),ie(this,N,void 0));get embedTitle(){return this.#a}set embedTitle(B){this.#a=B}#r=(ie(this,U),ie(this,E,{}));get embedEmojisMap(){return this.#r}set embedEmojisMap(B){this.#r=B}#o=(ie(this,k),ie(this,L,void 0));get url(){return this.#o}set url(B){this.#o=B}#h=(ie(this,O),ie(this,le,void 0));get thumbnail(){return this.#h}set thumbnail(B){this.#h=B}#l=(ie(this,ne),ie(this,de,void 0));get image(){return this.#l}set image(B){this.#l=B}#n=(ie(this,me),ie(this,fe,void 0));get video(){return this.#n}set video(B){this.#n=B}#c=(ie(this,pe),ie(this,ge,void 0));get provider(){return this.#c}set provider(B){this.#c=B}#d=(ie(this,ze),ie(this,be,!1));get lightTheme(){return this.#d}set lightTheme(B){this.#d=B}render(){let B=this.parseTitle(this.authorName),M=this.parseTitle(this.embedTitle);return l`<div style=${je({"background-color":this.color})} class="discord-left-border"></div>
			<div class="discord-embed-root">
				<div class="discord-embed-wrapper">
					<div class="discord-embed-grid">
						${I(this.provider,()=>l`<div class="discord-embed-provider">${this.provider}</div>`)}
						${I(B,()=>l`<div class="discord-embed-author">
									${I(this.authorImage,()=>l`<img src=${W(this.authorImage)} alt="" class="discord-author-image" />`)}
									${I(this.authorUrl,()=>l`<a
												href=${W(this.authorUrl)}
												target="_blank"
												rel="noopener noreferrer"
												class="discord-embed-author-block"
											>
												<span class="discord-embed-author-block">${B}</span>
											</a>`,()=>l`<span class="discord-embed-author-block">${B}</span>`)}
								</div>`)}
						${I(M,()=>l`<div class="discord-embed-title">
									${this.url?l`<a href="${this.url}" target="_blank" rel="noopener noreferrer"> ${M} </a>`:l`${M}`}
								</div>`)}
						<slot name="description"></slot>
						<slot name="fields"></slot>
						${I(this.image||this.video,()=>l`<div class=${Se({"discord-embed-media":!0,"discord-embed-media-video":Boolean(this.video)})}>
									${this.renderMedia()}
								</div>`)}
						${I(this.thumbnail,()=>l`<img src=${W(this.thumbnail)} alt="" class="discord-embed-thumbnail" />`)}
						<slot name="footer"></slot>
					</div>
				</div>
			</div>`}renderMedia(){if(this.video)return l`
				<video
					controls
					muted
					preload="none"
					poster=${W(this.image)}
					src=${W(this.video)}
					height="225"
					width="400"
					class="discord-embed-video"
				>
					<img src=${W(this.image)} alt="Discord embed media" class="discord-embed-image" />
				</video>
			`;if(this.image)return l`<img src=${W(this.image)} alt="Discord embed media" class="discord-embed-image" />`;return null}parseTitle(B){if(!B)return null;let M=[],q="";for(let S of B.split(`
`)){for(let y of S.split(" ")){let Z=cs(y)??this.embedEmojisMap[y]??{};if(Z.name)M.push(l`<discord-custom-emoji name=${Z.name} url=${W(Z.url)} embed-emoji></discord-custom-emoji>`);else q+=`${y} `;if(q===" ")M.push(l`<br />`)}M.push(q),q=""}return M.map((S)=>{if(typeof S==="string")return l`<span>${S}</span>`;return S})}constructor(){super(...arguments);ie(this,xe)}static{ie(t,i)}};return ye=t})();var ba=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},xa=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},Ql=(()=>{let e=[te("discord-embed-description")],s,i=[],t,a=Q;var d=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(ba(null,s={value:t},e,{kind:"class",name:t.name,metadata:r},null,i),d=t=s.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=Y`
		:host {
			font-size: 0.875rem;
			font-weight: 400;
			grid-column: 1/1;
			line-height: 1.125rem;
			margin-top: 8px;
			min-width: 0;
		}
	`;render(){return l`<slot></slot>`}static{xa(t,i)}};return d=t})();var At=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},Oe=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},h8=(()=>{let e=[te("discord-embed-footer")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[];var g=class extends a{static{t=this}static{let N=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f({attribute:"footer-image"})],b=[f({attribute:"footer-image-alt"})],o=[f({type:String,reflect:!0,converter:(U)=>ft(U),attribute:!0})],x=[oe({context:we,subscribe:!0}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],At(this,null,d,{kind:"accessor",name:"footerImage",static:!1,private:!1,access:{has:(U)=>("footerImage"in U),get:(U)=>U.footerImage,set:(U,J)=>{U.footerImage=J}},metadata:N},r,n),At(this,null,b,{kind:"accessor",name:"footerImageAlt",static:!1,private:!1,access:{has:(U)=>("footerImageAlt"in U),get:(U)=>U.footerImageAlt,set:(U,J)=>{U.footerImageAlt=J}},metadata:N},z,h),At(this,null,o,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(U)=>("timestamp"in U),get:(U)=>U.timestamp,set:(U,J)=>{U.timestamp=J}},metadata:N},w,_),At(this,null,x,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(U)=>("lightTheme"in U),get:(U)=>U.lightTheme,set:(U,J)=>{U.lightTheme=J}},metadata:N},p,m),At(null,s={value:t},e,{kind:"class",name:t.name,metadata:N},null,i),g=t=s.value,N)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:N})}static styles=Y`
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
	`;#e=Oe(this,r,void 0);get footerImage(){return this.#e}set footerImage(N){this.#e=N}#t=(Oe(this,n),Oe(this,z,void 0));get footerImageAlt(){return this.#t}set footerImageAlt(N){this.#t=N}#s=(Oe(this,h),Oe(this,w,void 0));get timestamp(){return this.#s}set timestamp(N){this.#s=N}#i=(Oe(this,_),Oe(this,p,!1));get lightTheme(){return this.#i}set lightTheme(N){this.#i=N}updateTimestamp(N){if(N&&!Number.isNaN(new Date(N).getTime()))this.timestamp=ft(N)}render(){return this.updateTimestamp(this.timestamp),l`${I(this.footerImage,()=>l`<img src=${W(this.footerImage)} alt=${W(this.footerImageAlt)} class="discord-footer-image" />`)}
			<slot></slot>
			${I(this.timestamp,()=>l`<span class="discord-footer-separator">&bull;</span>`)}
			${I(this.timestamp,()=>` ${this.timestamp}`,()=>null)}`}constructor(){super(...arguments);Oe(this,m)}static{Oe(t,i)}};return g=t})();var ya=T`
	<path
		fill="currentColor"
		d="M56 50.6667V13.3333C56 10.4 53.6 8 50.6667 8H13.3333C10.4 8 8 10.4 8 13.3333V50.6667C8 53.6 10.4 56 13.3333 56H50.6667C53.6 56 56 53.6 56 50.6667ZM22.6667 36L29.3333 44.0267L38.6667 32L50.6667 48H13.3333L22.6667 36Z"
	/>
`;function Vt(e={}){return l`<svg ${A(e)} aria-hidden="false" width="64" height="64" viewBox="0 0 64 64">${ya}</svg>`}var Ma=T`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M5 3C3.89543 3 3 3.89543 3 5V19C3 20.1046 3.89543 21 5 21H19C20.1046 21 21 20.1046 21 19V5C21 3.89543 20.1046 3 19 3H5ZM16.8995 8.41419L15.4853 6.99998L7 15.4853L8.41421 16.8995L16.8995 8.41419Z"
	/>
`;function Et(e){return l`<svg ${A(e||{})} class="discord-command-icon" aria-hidden="false" width="24" height="24" viewBox="0 0 24 24">
		${Ma}
	</svg>`}var Ha=T`
	<path
		d="M0.809739 3.59646L5.12565 0.468433C5.17446 0.431163 5.23323 0.408043 5.2951 0.401763C5.35698 0.395482 5.41943 0.406298 5.4752 0.432954C5.53096 0.45961 5.57776 0.50101 5.61013 0.552343C5.64251 0.603676 5.65914 0.662833 5.6581 0.722939V2.3707C10.3624 2.3707 11.2539 5.52482 11.3991 7.21174C11.4028 7.27916 11.3848 7.34603 11.3474 7.40312C11.3101 7.46021 11.2554 7.50471 11.1908 7.53049C11.1262 7.55626 11.0549 7.56204 10.9868 7.54703C10.9187 7.53201 10.857 7.49695 10.8104 7.44666C8.72224 5.08977 5.6581 5.63359 5.6581 5.63359V7.28135C5.65831 7.34051 5.64141 7.39856 5.60931 7.44894C5.5772 7.49932 5.53117 7.54004 5.4764 7.5665C5.42163 7.59296 5.3603 7.60411 5.29932 7.59869C5.23834 7.59328 5.18014 7.57151 5.13128 7.53585L0.809739 4.40892C0.744492 4.3616 0.691538 4.30026 0.655067 4.22975C0.618596 4.15925 0.599609 4.08151 0.599609 4.00269C0.599609 3.92386 0.618596 3.84612 0.655067 3.77562C0.691538 3.70511 0.744492 3.64377 0.809739 3.59646Z"
		fill="currentColor"
	/>
`;function Os(e={}){return l`<svg ${A(e)} class="discord-reply-icon" aria-hidden="false" width="12" height="8" viewBox="0 0 12 8">${Ha}</svg>`}var he=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},K=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},xi=(()=>{let e=[te("discord-reply")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[],G,L=[],O=[],X,le=[],ne=[],ce,de=[],me=[],ve,fe=[],pe=[],ue,ge=[],ze=[],_e,be=[],xe=[],ye,B=[],M=[],q,S=[],y=[],Z,Ue=[],Re=[],Pe,Ne=[],Le=[],Fe,qe=[],Ze=[],We,Ge=[],Ke=[];var Je=class extends a{static{t=this}static{let j=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f()],b=[f()],o=[f()],x=[f({type:Boolean})],g=[f({type:Boolean})],J=[f({type:Boolean,attribute:"official-app"})],G=[f({type:Boolean})],X=[f({type:Boolean})],ce=[f({type:Boolean})],ve=[f({attribute:"role-color"})],ue=[f({type:Boolean})],_e=[f({type:Boolean})],ye=[f({type:Boolean})],q=[f({attribute:"clan-icon"})],Z=[f({attribute:"clan-tag"})],Pe=[f({type:Boolean,reflect:!0})],Fe=[oe({context:we}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],We=[oe({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],he(this,null,d,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(u)=>("profile"in u),get:(u)=>u.profile,set:(u,D)=>{u.profile=D}},metadata:j},r,n),he(this,null,b,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(u)=>("author"in u),get:(u)=>u.author,set:(u,D)=>{u.author=D}},metadata:j},z,h),he(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(u)=>("avatar"in u),get:(u)=>u.avatar,set:(u,D)=>{u.avatar=D}},metadata:j},w,_),he(this,null,x,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(u)=>("bot"in u),get:(u)=>u.bot,set:(u,D)=>{u.bot=D}},metadata:j},p,m),he(this,null,g,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(u)=>("server"in u),get:(u)=>u.server,set:(u,D)=>{u.server=D}},metadata:j},N,U),he(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(u)=>("officialApp"in u),get:(u)=>u.officialApp,set:(u,D)=>{u.officialApp=D}},metadata:j},E,k),he(this,null,G,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(u)=>("op"in u),get:(u)=>u.op,set:(u,D)=>{u.op=D}},metadata:j},L,O),he(this,null,X,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(u)=>("verified"in u),get:(u)=>u.verified,set:(u,D)=>{u.verified=D}},metadata:j},le,ne),he(this,null,ce,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(u)=>("edited"in u),get:(u)=>u.edited,set:(u,D)=>{u.edited=D}},metadata:j},de,me),he(this,null,ve,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(u)=>("roleColor"in u),get:(u)=>u.roleColor,set:(u,D)=>{u.roleColor=D}},metadata:j},fe,pe),he(this,null,ue,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(u)=>("command"in u),get:(u)=>u.command,set:(u,D)=>{u.command=D}},metadata:j},ge,ze),he(this,null,_e,{kind:"accessor",name:"attachment",static:!1,private:!1,access:{has:(u)=>("attachment"in u),get:(u)=>u.attachment,set:(u,D)=>{u.attachment=D}},metadata:j},be,xe),he(this,null,ye,{kind:"accessor",name:"mentions",static:!1,private:!1,access:{has:(u)=>("mentions"in u),get:(u)=>u.mentions,set:(u,D)=>{u.mentions=D}},metadata:j},B,M),he(this,null,q,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(u)=>("clanIcon"in u),get:(u)=>u.clanIcon,set:(u,D)=>{u.clanIcon=D}},metadata:j},S,y),he(this,null,Z,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(u)=>("clanTag"in u),get:(u)=>u.clanTag,set:(u,D)=>{u.clanTag=D}},metadata:j},Ue,Re),he(this,null,Pe,{kind:"accessor",name:"deleted",static:!1,private:!1,access:{has:(u)=>("deleted"in u),get:(u)=>u.deleted,set:(u,D)=>{u.deleted=D}},metadata:j},Ne,Le),he(this,null,Fe,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(u)=>("lightTheme"in u),get:(u)=>u.lightTheme,set:(u,D)=>{u.lightTheme=D}},metadata:j},qe,Ze),he(this,null,We,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(u)=>("compactMode"in u),get:(u)=>u.compactMode,set:(u,D)=>{u.compactMode=D}},metadata:j},Ge,Ke),he(null,s={value:t},e,{kind:"class",name:t.name,metadata:j},null,i),Je=t=s.value,j)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:j})}static styles=Y`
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
	`;#e=K(this,r,void 0);get profile(){return this.#e}set profile(j){this.#e=j}#t=(K(this,n),K(this,z,"User"));get author(){return this.#t}set author(j){this.#t=j}#s=(K(this,h),K(this,w,void 0));get avatar(){return this.#s}set avatar(j){this.#s=j}#i=(K(this,_),K(this,p,!1));get bot(){return this.#i}set bot(j){this.#i=j}#a=(K(this,m),K(this,N,!1));get server(){return this.#a}set server(j){this.#a=j}#r=(K(this,U),K(this,E,!1));get officialApp(){return this.#r}set officialApp(j){this.#r=j}#o=(K(this,k),K(this,L,!1));get op(){return this.#o}set op(j){this.#o=j}#h=(K(this,O),K(this,le,!1));get verified(){return this.#h}set verified(j){this.#h=j}#l=(K(this,ne),K(this,de,!1));get edited(){return this.#l}set edited(j){this.#l=j}#n=(K(this,me),K(this,fe,void 0));get roleColor(){return this.#n}set roleColor(j){this.#n=j}#c=(K(this,pe),K(this,ge,!1));get command(){return this.#c}set command(j){this.#c=j}#d=(K(this,ze),K(this,be,!1));get attachment(){return this.#d}set attachment(j){this.#d=j}#m=(K(this,xe),K(this,B,!1));get mentions(){return this.#m}set mentions(j){this.#m=j}#v=(K(this,M),K(this,S,void 0));get clanIcon(){return this.#v}set clanIcon(j){this.#v=j}#f=(K(this,y),K(this,Ue,void 0));get clanTag(){return this.#f}set clanTag(j){this.#f=j}#p=(K(this,Re),K(this,Ne,!1));get deleted(){return this.#p}set deleted(j){this.#p=j}#u=(K(this,Le),K(this,qe,!1));get lightTheme(){return this.#u}set lightTheme(j){this.#u=j}#g=(K(this,Ze),K(this,Ge,!1));get compactMode(){return this.#g}set compactMode(j){this.#g=j}resolveAvatar(j){return Te[j]??j??Te.default}render(){let j={author:this.author,bot:this.bot,verified:this.verified,officialApp:this.officialApp,op:this.op,server:this.server,roleColor:this.roleColor,clanIcon:this.clanIcon,clanTag:this.clanTag},u=Reflect.get(lt,this.profile)??{},D={...j,...u,avatar:this.resolveAvatar(u.avatar??this.avatar)},De=ds(D.clanIcon),Qe=D.clanTag?.slice(0,4),Ye=l`
			${I(D.bot&&!D.server&&!D.officialApp,()=>l`<span class="discord-application-tag">${D.verified?Ee():""}App</span>`)}
			${I(D.server&&!D.bot&&!D.officialApp,()=>l`<span class="discord-application-tag">Server</span>`)}
			${I(D.officialApp&&!D.server&&!D.bot,()=>l`<span class="discord-application-tag">${Ee()}OFFICIAL</span>`)}
		`;return l`${I(this.compactMode||this.deleted,()=>l`<div class="discord-reply-badge">${Os()}</div>`,()=>l`<img class="discord-replied-message-avatar" src="${W(D.avatar)}" alt="${W(D.author)}" />`)}
		${I(this.deleted,()=>l`<div class="discord-replied-deleted-message-content"><em>Original message was deleted</em></div>`,()=>l`${Ye}
					<span class="discord-replied-message-username" style=${je({color:D.roleColor})}
						>${I(this.mentions,()=>"@")}${D.author}</span
					>
					${I(D.clanIcon&&D.clanTag&&D.clanTag?.length>0,()=>l`<span class="discord-clan-tag">
								${De==="string"?l`<img
											srcset=${W(De)}
											alt=${W(Qe)}
											width="12"
											height="12"
											draggable="false"
										/>`:De}
								<span>${Qe}</span>
							</span>`)}
					<!-- display: inline -->
					<div class="discord-replied-message-content"
						><slot></slot>${I(this.edited,()=>l`<span class="discord-message-edited">(edited)</span>`)}</div
					>
					${I(this.command,()=>Et({class:"discord-replied-message-content-icon"}),()=>I(this.attachment,()=>Vt({class:"discord-replied-message-content-icon"})))}`)}`}constructor(){super(...arguments);K(this,Ke)}static{K(t,i)}};return Je=t})();var wa=T`
	<path d="M4.61241 0L6 0.845294L1.38759 10L0 9.15471L4.61241 0Z" fill="currentColor" />
`;function Us(e={}){return l`<svg ${A(e)} class="discord-command-icon" aria-hidden="false" width="6" height="10" viewBox="0 0 6 10" fill="none">
		${wa}
	</svg>`}var $a=T`
	<path fill="currentColor" d="M2.06 7.61c-.25.95.31 1.92 1.26 2.18l4.3 1.15c.94.25 1.91-.31 2.17-1.26l1.15-4.3c.25-.94-.31-1.91-1.26-2.17l-4.3-1.15c-.94-.25-1.91.31-2.17 1.26l-1.15 4.3ZM12.98 7.87a2 2 0 0 0 1.75 2.95H20a2 2 0 0 0 1.76-2.95l-2.63-4.83a2 2 0 0 0-3.51 0l-2.63 4.83ZM5.86 13.27a.89.89 0 0 1 1.28 0l.75.77a.9.9 0 0 0 .54.26l1.06.12c.5.06.85.52.8 1.02l-.13 1.08c-.02.2.03.42.14.6l.56.92c.27.43.14 1-.28 1.26l-.9.58a.92.92 0 0 0-.37.48l-.36 1.02a.9.9 0 0 1-1.15.57l-1-.36a.89.89 0 0 0-.6 0l-1 .36a.9.9 0 0 1-1.15-.57l-.36-1.02a.92.92 0 0 0-.37-.48l-.9-.58a.93.93 0 0 1-.28-1.26l.56-.93c.11-.17.16-.38.14-.59l-.12-1.08c-.06-.5.3-.96.8-1.02l1.05-.12a.9.9 0 0 0 .54-.26l.75-.77ZM18.52 13.71a1.1 1.1 0 0 0-2.04 0l-.46 1.24c-.19.5-.57.88-1.07 1.07l-1.24.46a1.1 1.1 0 0 0 0 2.04l1.24.46c.5.19.88.57 1.07 1.07l.46 1.24c.35.95 1.7.95 2.04 0l.46-1.24c.19-.5.57-.88 1.07-1.07l1.24-.46a1.1 1.1 0 0 0 0-2.04l-1.24-.46a1.8 1.8 0 0 1-1.07-1.07l-.46-1.24Z">
	</path>
`;function Rs(e={}){return l`<svg ${A(e)} class="discord-command-icon-name" aria-hidden="false" width="10" height="10" viewBox="0 0 24 24" fill="none">
		${$a}
	</svg>`}var ka=T`
	<path fill="currentColor" d="M5.3 9.3a1 1 0 0 1 1.4 0l5.3 5.29 5.3-5.3a1 1 0 1 1 1.4 1.42l-6 6a1 1 0 0 1-1.4 0l-6-6a1 1 0 0 1 0-1.42Z"></path>
`;function ms(e={}){return l`<svg ${A(e)} aria-hidden="false" width="18" height="18" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
		${ka}
	</svg>`}var Ca=T`
	<path fill="color-mix( in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%" d="M12 22a10 10 0 1 0-8.45-4.64c.13.19.11.44-.04.61l-2.06 2.37A1 1 0 0 0 2.2 22H12Z" class="">
    </path>
`;function Ps(e={}){return l`<svg ${A(e)} aria-hidden="false" width="16" height="16" viewBox="0 0 24 24" fill="none">${Ca}</svg>`}var re=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},F=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},nn=(()=>{let e=[te("discord-command")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[],G,L=[],O=[],X,le=[],ne=[],ce,de=[],me=[],ve,fe=[],pe=[],ue,ge=[],ze=[],_e,be=[],xe=[],ye,B=[],M=[],q,S=[],y=[],Z,Ue=[],Re=[],Pe,Ne=[],Le=[],Fe,qe=[],Ze=[],We,Ge=[],Ke=[],Je,j=[],u=[],D,De=[],Qe=[];var Ye=class extends a{static{t=this}static{let V=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f({attribute:"profile"})],b=[f({attribute:"author"})],o=[f({attribute:"avatar"})],x=[f({attribute:"role-color"})],g=[f({attribute:"command"})],J=[f({attribute:"type"})],G=[f({attribute:"context-user-profile"})],X=[f({attribute:"context-user-name"})],ce=[f({attribute:"context-user-image"})],ve=[f({attribute:"context-user-role-color"})],ue=[f({type:Boolean,attribute:"context-user-bot"})],_e=[f({type:Boolean,attribute:"context-user-bot-verified"})],ye=[f({type:Boolean,attribute:"context-command-reply"})],q=[f({type:Boolean,attribute:"context-attachment-reply"})],Z=[f({type:String,attribute:"context-message-reply"})],Pe=[f({type:Boolean,attribute:"context-message-deleted"})],Fe=[f({type:Boolean,attribute:"context-user-application-official"})],We=[f({type:Boolean,attribute:"context-user-server"})],Je=[oe({context:Ve}),f({type:Boolean,reflect:!0,attribute:"compact-mode"})],D=[oe({context:we}),f({type:Boolean,reflect:!0,attribute:"light-theme"})],re(this,null,d,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(v)=>("profile"in v),get:(v)=>v.profile,set:(v,P)=>{v.profile=P}},metadata:V},r,n),re(this,null,b,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(v)=>("author"in v),get:(v)=>v.author,set:(v,P)=>{v.author=P}},metadata:V},z,h),re(this,null,o,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(v)=>("avatar"in v),get:(v)=>v.avatar,set:(v,P)=>{v.avatar=P}},metadata:V},w,_),re(this,null,x,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(v)=>("roleColor"in v),get:(v)=>v.roleColor,set:(v,P)=>{v.roleColor=P}},metadata:V},p,m),re(this,null,g,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(v)=>("command"in v),get:(v)=>v.command,set:(v,P)=>{v.command=P}},metadata:V},N,U),re(this,null,J,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(v)=>("type"in v),get:(v)=>v.type,set:(v,P)=>{v.type=P}},metadata:V},E,k),re(this,null,G,{kind:"accessor",name:"contextUserProfile",static:!1,private:!1,access:{has:(v)=>("contextUserProfile"in v),get:(v)=>v.contextUserProfile,set:(v,P)=>{v.contextUserProfile=P}},metadata:V},L,O),re(this,null,X,{kind:"accessor",name:"contextUserName",static:!1,private:!1,access:{has:(v)=>("contextUserName"in v),get:(v)=>v.contextUserName,set:(v,P)=>{v.contextUserName=P}},metadata:V},le,ne),re(this,null,ce,{kind:"accessor",name:"contextUserAvatar",static:!1,private:!1,access:{has:(v)=>("contextUserAvatar"in v),get:(v)=>v.contextUserAvatar,set:(v,P)=>{v.contextUserAvatar=P}},metadata:V},de,me),re(this,null,ve,{kind:"accessor",name:"contextUserRoleColor",static:!1,private:!1,access:{has:(v)=>("contextUserRoleColor"in v),get:(v)=>v.contextUserRoleColor,set:(v,P)=>{v.contextUserRoleColor=P}},metadata:V},fe,pe),re(this,null,ue,{kind:"accessor",name:"contextUserBot",static:!1,private:!1,access:{has:(v)=>("contextUserBot"in v),get:(v)=>v.contextUserBot,set:(v,P)=>{v.contextUserBot=P}},metadata:V},ge,ze),re(this,null,_e,{kind:"accessor",name:"contextUserBotVerified",static:!1,private:!1,access:{has:(v)=>("contextUserBotVerified"in v),get:(v)=>v.contextUserBotVerified,set:(v,P)=>{v.contextUserBotVerified=P}},metadata:V},be,xe),re(this,null,ye,{kind:"accessor",name:"contextCommandReply",static:!1,private:!1,access:{has:(v)=>("contextCommandReply"in v),get:(v)=>v.contextCommandReply,set:(v,P)=>{v.contextCommandReply=P}},metadata:V},B,M),re(this,null,q,{kind:"accessor",name:"contextAttachmentReply",static:!1,private:!1,access:{has:(v)=>("contextAttachmentReply"in v),get:(v)=>v.contextAttachmentReply,set:(v,P)=>{v.contextAttachmentReply=P}},metadata:V},S,y),re(this,null,Z,{kind:"accessor",name:"contextMessageReply",static:!1,private:!1,access:{has:(v)=>("contextMessageReply"in v),get:(v)=>v.contextMessageReply,set:(v,P)=>{v.contextMessageReply=P}},metadata:V},Ue,Re),re(this,null,Pe,{kind:"accessor",name:"contextMessageDeleted",static:!1,private:!1,access:{has:(v)=>("contextMessageDeleted"in v),get:(v)=>v.contextMessageDeleted,set:(v,P)=>{v.contextMessageDeleted=P}},metadata:V},Ne,Le),re(this,null,Fe,{kind:"accessor",name:"contextUserOfficialApplication",static:!1,private:!1,access:{has:(v)=>("contextUserOfficialApplication"in v),get:(v)=>v.contextUserOfficialApplication,set:(v,P)=>{v.contextUserOfficialApplication=P}},metadata:V},qe,Ze),re(this,null,We,{kind:"accessor",name:"contextUserServer",static:!1,private:!1,access:{has:(v)=>("contextUserServer"in v),get:(v)=>v.contextUserServer,set:(v,P)=>{v.contextUserServer=P}},metadata:V},Ge,Ke),re(this,null,Je,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(v)=>("compactMode"in v),get:(v)=>v.compactMode,set:(v,P)=>{v.compactMode=P}},metadata:V},j,u),re(this,null,D,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(v)=>("lightTheme"in v),get:(v)=>v.lightTheme,set:(v,P)=>{v.lightTheme=P}},metadata:V},De,Qe),re(null,s={value:t},e,{kind:"class",name:t.name,metadata:V},null,i),Ye=t=s.value,V)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:V})}static styles=[xi.styles,Y`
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
		`];#e=F(this,r,void 0);get profile(){return this.#e}set profile(V){this.#e=V}#t=(F(this,n),F(this,z,"User"));get author(){return this.#t}set author(V){this.#t=V}#s=(F(this,h),F(this,w,void 0));get avatar(){return this.#s}set avatar(V){this.#s=V}#i=(F(this,_),F(this,p,void 0));get roleColor(){return this.#i}set roleColor(V){this.#i=V}#a=(F(this,m),F(this,N,void 0));get command(){return this.#a}set command(V){this.#a=V}#r=(F(this,U),F(this,E,"slash_command"));get type(){return this.#r}set type(V){this.#r=V}#o=(F(this,k),F(this,L,void 0));get contextUserProfile(){return this.#o}set contextUserProfile(V){this.#o=V}#h=(F(this,O),F(this,le,"User"));get contextUserName(){return this.#h}set contextUserName(V){this.#h=V}#l=(F(this,ne),F(this,de,void 0));get contextUserAvatar(){return this.#l}set contextUserAvatar(V){this.#l=V}#n=(F(this,me),F(this,fe,void 0));get contextUserRoleColor(){return this.#n}set contextUserRoleColor(V){this.#n=V}#c=(F(this,pe),F(this,ge,!1));get contextUserBot(){return this.#c}set contextUserBot(V){this.#c=V}#d=(F(this,ze),F(this,be,!1));get contextUserBotVerified(){return this.#d}set contextUserBotVerified(V){this.#d=V}#m=(F(this,xe),F(this,B,!1));get contextCommandReply(){return this.#m}set contextCommandReply(V){this.#m=V}#v=(F(this,M),F(this,S,!1));get contextAttachmentReply(){return this.#v}set contextAttachmentReply(V){this.#v=V}#f=(F(this,y),F(this,Ue,void 0));get contextMessageReply(){return this.#f}set contextMessageReply(V){this.#f=V}#p=(F(this,Re),F(this,Ne,!1));get contextMessageDeleted(){return this.#p}set contextMessageDeleted(V){this.#p=V}#u=(F(this,Le),F(this,qe,!1));get contextUserOfficialApplication(){return this.#u}set contextUserOfficialApplication(V){this.#u=V}#g=(F(this,Ze),F(this,Ge,!1));get contextUserServer(){return this.#g}set contextUserServer(V){this.#g=V}#z=(F(this,Ke),F(this,j,!1));get compactMode(){return this.#z}set compactMode(V){this.#z=V}#_=(F(this,u),F(this,De,!1));get lightTheme(){return this.#_}set lightTheme(V){this.#_=V}validCommandTypes=(F(this,Qe),new Set(["user_command","message_command","slash_command"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordCommand `type` prop must be a string.");else if(!this.validCommandTypes.has(this.type))throw RangeError("DiscordCommand `type` prop must be one of: 'uer_command', 'message_command' or 'slash_command'")}}resolveAvatar(V){return Te[V]??V??Te.default}render(){this.checkType();let V={author:this.author,bot:!1,verified:!1,server:!1,roleColor:this.roleColor},v=Reflect.get(lt,this.profile)??{},P={...V,...v,avatar:this.resolveAvatar(v.avatar??this.avatar)},jt={author:this.contextUserName,bot:this.contextUserBot,verified:this.contextUserBotVerified,server:!1,roleColor:this.contextUserRoleColor},ut=Reflect.get(lt,this.contextUserProfile)??{},He={...jt,...ut,avatar:this.resolveAvatar(ut.avatar??this.contextUserAvatar)},It=this.contextMessageDeleted?l`<em class="discord-message-deleted">Original message was deleted</em>`:this.contextMessageReply;return l`
			${I(this.compactMode,()=>l`<div class="discord-reply-badge">${Us()}</div>`,()=>l`<img class="discord-replied-message-avatar" src="${W(P.avatar)}" alt="${W(P.author)}" />`)}
			<span class="discord-replied-message-username" style=${je({color:P.roleColor??""})}>${P.author}</span>
			<span> used </span>
			${I(this.type==="slash_command",()=>l`<div class="discord-replied-message-content discord-slash-command-name">
						${Rs()}<span>${this.command}</span>
					</div>`)}
			${I(this.type==="user_command",()=>l`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${ms({class:"discord-arrow-right-icon"})}
						<div class="discord-context-user">
							${I(!this.compactMode,()=>l`<img
										class="discord-replied-message-avatar"
										src="${W(He.avatar)}"
										alt="${W(He.author)}"
									/>`)}
							<span class="discord-replied-message-username" style=${je({color:He.roleColor??""})}
								>${He.author}</span
							>
						</div>`)}
			${I(this.type==="message_command",()=>l`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${ms({class:"discord-arrow-right-icon"})}
						${I(!this.contextMessageDeleted,()=>l`<div class="discord-context-user">
									${I(!this.compactMode,()=>I(!this.contextUserOfficialApplication,()=>l`<img
													class="discord-replied-message-avatar"
													src="${W(He.avatar)}"
													alt="${W(He.author)}"
												/>`,()=>l`<img
													class="discord-replied-message-avatar"
													src="${W(Te.blue)}"
													alt="OFFICIALAPPLICATION"
												/>`))}
									${I(He.bot,()=>l`<span class="discord-application-tag">${He.verified?Ee():""}App</span>`,()=>I(this.contextUserServer,()=>l`<span class="discord-application-tag">SERVER</span>`,()=>I(this.contextUserOfficialApplication,()=>l`<span class="discord-application-tag">${Ee()}OFFICIAL</span>`)))}
									<span class="discord-replied-message-username" style=${je({color:He.roleColor??""})}
										>${He.author}</span
									><span></span>
								</div>`,()=>I(this.contextMessageDeleted,()=>Ps({class:"discord-message-margintop",style:"margin-right: 3px;"})))}
						<div class="discord-replied-message-content discord-message-margintop">${It}</div>
						${I(this.contextCommandReply&&!this.contextMessageDeleted,()=>Et({class:"discord-replied-message-content-icon discord-message-margintop"}),()=>I(this.contextAttachmentReply,()=>Vt({class:"discord-replied-message-content-icon discord-message-margintop"})))} `)}
		`}static{F(t,i)}};return Ye=t})();var Ta=T`
	<path
		fill="currentColor"
		d="M10 5V3H5.375C4.06519 3 3 4.06519 3 5.375V18.625C3 19.936 4.06519 21 5.375 21H18.625C19.936 21 21 19.936 21 18.625V14H19V19H5V5H10Z"
	/>
	<path fill="currentColor" d="M21 2.99902H14V4.99902H17.586L9.29297 13.292L10.707 14.706L19 6.41302V9.99902H21V2.99902Z"
	/>
`;function Ns(e={}){return l`<svg ${A(e)} class="discord-button-launch" aria-hidden="false" width="16" height="16" viewBox="0 0 24 24">
		${Ta}
	</svg>`}var nt=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},ke=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},xn=(()=>{let e=[te("discord-button")],s,i=[],t,a=Q,d,r=[],n=[],b,z=[],h=[],o,w=[],_=[],x,p=[],m=[],g,N=[],U=[],J,E=[],k=[];var G=class extends a{static{t=this}static{let L=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(d=[f({reflect:!0,attribute:"emoji"})],b=[f({reflect:!0,attribute:"emoji-name"})],o=[f({reflect:!0,attribute:"url"})],x=[f({type:Boolean,reflect:!0,attribute:"disabled"})],g=[f({reflect:!0,attribute:"type"})],J=[f({reflect:!0,attribute:"modal-id"})],nt(this,null,d,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(O)=>("emoji"in O),get:(O)=>O.emoji,set:(O,X)=>{O.emoji=X}},metadata:L},r,n),nt(this,null,b,{kind:"accessor",name:"emojiName",static:!1,private:!1,access:{has:(O)=>("emojiName"in O),get:(O)=>O.emojiName,set:(O,X)=>{O.emojiName=X}},metadata:L},z,h),nt(this,null,o,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(O)=>("url"in O),get:(O)=>O.url,set:(O,X)=>{O.url=X}},metadata:L},w,_),nt(this,null,x,{kind:"accessor",name:"disabled",static:!1,private:!1,access:{has:(O)=>("disabled"in O),get:(O)=>O.disabled,set:(O,X)=>{O.disabled=X}},metadata:L},p,m),nt(this,null,g,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(O)=>("type"in O),get:(O)=>O.type,set:(O,X)=>{O.type=X}},metadata:L},N,U),nt(this,null,J,{kind:"accessor",name:"modalId",static:!1,private:!1,access:{has:(O)=>("modalId"in O),get:(O)=>O.modalId,set:(O,X)=>{O.modalId=X}},metadata:L},E,k),nt(null,s={value:t},e,{kind:"class",name:t.name,metadata:L},null,i),G=t=s.value,L)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:L})}static styles=Y`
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
	`;#e=ke(this,r,void 0);get emoji(){return this.#e}set emoji(L){this.#e=L}#t=(ke(this,n),ke(this,z,"emoji"));get emojiName(){return this.#t}set emojiName(L){this.#t=L}#s=(ke(this,h),ke(this,w,void 0));get url(){return this.#s}set url(L){this.#s=L}#i=(ke(this,_),ke(this,p,!1));get disabled(){return this.#i}set disabled(L){this.#i=L}#a=(ke(this,m),ke(this,N,"secondary"));get type(){return this.#a}set type(L){this.#a=L}#r=(ke(this,U),ke(this,E,void 0));get modalId(){return this.#r}set modalId(L){this.#r=L}validButtonTypes=(ke(this,k),new Set(["primary","secondary","success","destructive"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordButton `type` prop must be a string.");else if(!this.validButtonTypes.has(this.type))throw RangeError("DiscordButton `type` prop must be one of: 'primary', 'secondary', 'success', 'destructive'")}}checkParentElement(){if(this.parentElement?.tagName.toLowerCase()!=="discord-action-row")throw new Ss("All <discord-button> components must be direct children of <discord-action-row>.")}handleButtonClick(){if(this.modalId){let L=this.parentElement?.parentElement?.parentElement?.parentElement;if(L?.tagName?.toLowerCase()==="discord-messages"){let O=L?.querySelector("discord-modal"),X=O?.shadowRoot?.querySelector(`dialog#${this.modalId}`),le=X?.querySelector("div.discord-modal-box");if(X instanceof HTMLDialogElement&&le instanceof HTMLDivElement){if(X.showModal(),le.style.display="flex",O){let ne=globalThis.getComputedStyle(globalThis.document.body).overflow;O.originalBodyOverflow=ne,globalThis.document.body.style.overflow="hidden"}}}}}render(){this.checkType(),this.checkParentElement();let L=this.url&&!this.disabled,O=l`
			${I(this.emoji,()=>l`<img src=${this.emoji} alt=${this.emojiName} draggable="true" class="emoji" />`)}
			<span>
				<slot></slot>
			</span>
			${I(this.url,()=>Ns())}
		`;if(L)return l`<a class="secondary" href=${this.url} target="_blank" rel="noopener noreferrer">${O}</a>`;return l`<button
			class=${Se({[this.type]:!0,disabled:this.disabled,hoverable:!this.disabled})}
			@click=${this.handleButtonClick}
		>
			${O}
		</button>`}static{ke(t,i)}};return G=t})();var Aa=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},Va=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},$n=(()=>{let e=[te("discord-attachments")],s,i=[],t,a=Q;var d=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Aa(null,s={value:t},e,{kind:"class",name:t.name,metadata:r},null,i),d=t=s.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=Y`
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
	`;render(){return l`<slot></slot>`}static{Va(t,i)}};return d=t})();var Ea=function(e,s,i,t,a,d){function r(g){if(g!==void 0&&typeof g!=="function")throw TypeError("Function expected");return g}var n=t.kind,b=n==="getter"?"get":n==="setter"?"set":"value",z=!s&&e?t.static?e:e.prototype:null,h=s||(z?Object.getOwnPropertyDescriptor(z,t.name):{}),o,w=!1;for(var _=i.length-1;_>=0;_--){var x={};for(var p in t)x[p]=p==="access"?{}:t[p];for(var p in t.access)x.access[p]=t.access[p];x.addInitializer=function(g){if(w)throw TypeError("Cannot add initializers after decoration has completed");d.push(r(g||null))};var m=(0,i[_])(n==="accessor"?{get:h.get,set:h.set}:h[b],x);if(n==="accessor"){if(m===void 0)continue;if(m===null||typeof m!=="object")throw TypeError("Object expected");if(o=r(m.get))h.get=o;if(o=r(m.set))h.set=o;if(o=r(m.init))a.unshift(o)}else if(o=r(m))if(n==="field")a.unshift(o);else h[b]=o}if(z)Object.defineProperty(z,t.name,h);w=!0},ja=function(e,s,i){var t=arguments.length>2;for(var a=0;a<s.length;a++)i=t?s[a].call(e,i):s[a].call(e);return t?i:void 0},Vn=(()=>{let e=[te("discord-action-row")],s,i=[],t,a=Q;var d=class extends a{static{t=this}static{let r=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Ea(null,s={value:t},e,{kind:"class",name:t.name,metadata:r},null,i),d=t=s.value,r)Object.defineProperty(t,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:r})}static styles=Y`
		:host {
			display: flex;
			flex-wrap: wrap;
		}
	`;render(){return l`<slot></slot>`}static{ja(t,i)}};return d=t})();
